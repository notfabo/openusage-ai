use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{Duration, Instant},
};

use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tokio::sync::{Mutex, Notify};

use crate::{
    models::usage::{ProviderStatus, ProviderUsageCard, UsageSnapshot},
    providers::{
        adapter::ProviderFetchContext,
        registry::ProviderRegistry,
    },
};

struct UsageCacheState {
    last_snapshot: Option<UsageSnapshot>,
    last_successful_snapshot: Option<UsageSnapshot>,
    last_refresh_at: Option<Instant>,
    refresh_in_progress: bool,
}

enum RefreshTurn {
    Refresh {
        previous_snapshot: Option<UsageSnapshot>,
    },
    ReturnCached(UsageSnapshot),
}

pub struct UsageService {
    registry: Arc<ProviderRegistry>,
    cache_state: Mutex<UsageCacheState>,
    cache_signal: Notify,
}

impl UsageService {
    pub fn new(registry: Arc<ProviderRegistry>) -> Self {
        Self {
            registry,
            cache_state: Mutex::new(UsageCacheState {
                last_snapshot: None,
                last_successful_snapshot: None,
                last_refresh_at: None,
                refresh_in_progress: false,
            }),
            cache_signal: Notify::new(),
        }
    }

    pub async fn get_usage_snapshot(&self, force_refresh: bool) -> Result<UsageSnapshot, String> {
        let app_config = self.registry.get_app_config()?;
        let refresh_ttl = Duration::from_secs(u64::from(app_config.refresh_interval_minutes) * 60);

        match self
            .acquire_refresh_turn(force_refresh, refresh_ttl)
            .await?
        {
            RefreshTurn::ReturnCached(snapshot) => Ok(snapshot),
            RefreshTurn::Refresh { previous_snapshot } => {
                println!(
                    "usage snapshot fetch: {}",
                    if force_refresh { "manual refresh" } else { "live fetch" }
                );
                let snapshot_result = self.build_snapshot(previous_snapshot.clone()).await;

                match snapshot_result {
                    Ok(snapshot) => {
                        let update_success_cache = has_usable_provider_data(&snapshot);
                        self.finish_refresh(Some(snapshot.clone()), update_success_cache)
                            .await;
                        Ok(snapshot)
                    }
                    Err(error) => {
                        eprintln!("usage refresh failed: {error}");
                        self.finish_refresh(previous_snapshot.clone(), false).await;

                        if let Some(snapshot) = previous_snapshot {
                            Ok(snapshot)
                        } else if let Some(snapshot) = self.get_cached_snapshot().await {
                            Ok(snapshot)
                        } else {
                            Err(error)
                        }
                    }
                }
            }
        }
    }

    async fn acquire_refresh_turn(
        &self,
        force_refresh: bool,
        refresh_ttl: Duration,
    ) -> Result<RefreshTurn, String> {
        loop {
            let notified = self.cache_signal.notified();
            let mut cache_state = self.cache_state.lock().await;

            if !force_refresh {
                if let Some(snapshot) = get_fresh_cached_snapshot(&cache_state, refresh_ttl) {
                    println!("usage snapshot fetch: using cached snapshot");
                    return Ok(RefreshTurn::ReturnCached(snapshot));
                }
            }

            if !cache_state.refresh_in_progress {
                cache_state.refresh_in_progress = true;
                let previous_snapshot = cache_state
                    .last_snapshot
                    .clone()
                    .or_else(|| cache_state.last_successful_snapshot.clone());

                return Ok(RefreshTurn::Refresh { previous_snapshot });
            }

            drop(cache_state);
            notified.await;

            let cache_state = self.cache_state.lock().await;
            if !cache_state.refresh_in_progress {
                if let Some(snapshot) = cache_state.last_snapshot.clone().or_else(|| {
                    cache_state.last_successful_snapshot.clone()
                }) {
                    println!("usage snapshot fetch: joined in-flight refresh");
                    return Ok(RefreshTurn::ReturnCached(snapshot));
                }
            }
        }
    }

    async fn build_snapshot(
        &self,
        previous_snapshot: Option<UsageSnapshot>,
    ) -> Result<UsageSnapshot, String> {
        let generated_at = OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .map_err(|error| format!("failed to format snapshot timestamp: {error}"))?;
        let providers = self.registry.get_providers()?;
        let context = ProviderFetchContext {
            generated_at: &generated_at,
        };
        let previous_cards = previous_snapshot
            .as_ref()
            .map(snapshot_cards_by_id)
            .unwrap_or_default();
        let mut provider_cards = Vec::with_capacity(providers.len());

        for provider in providers {
            let card = match provider.fetch_usage(&context).await {
                Ok(card) => card.normalize_percent_used(),
                Err(error) => {
                    eprintln!("provider [{}] failed: {error}", provider.id());
                    provider.build_error_card(&error, previous_cards.get(provider.id()).copied())
                }
            };
            provider_cards.push(card);
        }

        Ok(UsageSnapshot {
            generated_at,
            providers: provider_cards,
        })
    }

    async fn finish_refresh(
        &self,
        snapshot: Option<UsageSnapshot>,
        update_success_cache: bool,
    ) {
        let mut cache_state = self.cache_state.lock().await;

        if let Some(snapshot) = snapshot {
            cache_state.last_snapshot = Some(snapshot.clone());
            cache_state.last_refresh_at = Some(Instant::now());

            if update_success_cache || has_usable_provider_data(&snapshot) {
                cache_state.last_successful_snapshot = Some(snapshot);
            }
        }

        cache_state.refresh_in_progress = false;
        drop(cache_state);
        self.cache_signal.notify_waiters();
    }

    async fn get_cached_snapshot(&self) -> Option<UsageSnapshot> {
        let cache_state = self.cache_state.lock().await;
        cache_state
            .last_snapshot
            .clone()
            .or_else(|| cache_state.last_successful_snapshot.clone())
    }
}

fn snapshot_cards_by_id(snapshot: &UsageSnapshot) -> BTreeMap<String, &ProviderUsageCard> {
    snapshot
        .providers
        .iter()
        .map(|card| (card.provider_id.clone(), card))
        .collect()
}

fn has_usable_provider_data(snapshot: &UsageSnapshot) -> bool {
    snapshot.providers.is_empty()
        || snapshot
            .providers
            .iter()
            .any(|card| !matches!(card.status, ProviderStatus::Error))
}

fn get_fresh_cached_snapshot(
    cache_state: &UsageCacheState,
    refresh_ttl: Duration,
) -> Option<UsageSnapshot> {
    let last_refresh_at = cache_state.last_refresh_at?;

    if last_refresh_at.elapsed() > refresh_ttl {
        return None;
    }

    cache_state
        .last_snapshot
        .clone()
        .or_else(|| cache_state.last_successful_snapshot.clone())
}
