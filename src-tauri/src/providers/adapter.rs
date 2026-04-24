use std::sync::Arc;

use async_trait::async_trait;
use serde::Serialize;

use crate::models::{
    app_config::AppConfig,
    usage::{
        DataSourceKind, ProviderStatus, ProviderUsageCard, QuotaWindow, UsageQuota, UsageUnit,
    },
};

pub struct ProviderFetchContext<'a> {
    pub generated_at: &'a str,
}

#[allow(dead_code)]
#[async_trait]
pub trait ProviderAdapter: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn source(&self) -> DataSourceKind;
    fn supports_credentials(&self) -> bool;
    async fn fetch_usage(
        &self,
        context: &ProviderFetchContext<'_>,
    ) -> Result<ProviderUsageCard, String>;
    fn build_error_card(
        &self,
        error_message: &str,
        previous_card: Option<&ProviderUsageCard>,
    ) -> ProviderUsageCard {
        if let Some(previous_card) = previous_card {
            let mut cached_card = previous_card.clone();
            cached_card.source = DataSourceKind::Cache;
            cached_card.status = ProviderStatus::Error;
            cached_card.subtitle = Some(format!("Falha ao atualizar provider: {error_message}"));
            return cached_card.normalize_percent_used();
        }

        ProviderUsageCard {
            provider_id: self.id().to_string(),
            provider_name: self.display_name().to_string(),
            plan_name: "Indisponivel".to_string(),
            source: self.source(),
            status: ProviderStatus::Error,
            percent_used: None,
            quota: UsageQuota {
                unit: UsageUnit::Requests,
                window: QuotaWindow::Custom,
                used: 0.0,
                limit: None,
                reset_at: None,
            },
            subtitle: Some(format!("Falha ao atualizar provider: {error_message}")),
            last_updated_at: None,
        }
        .normalize_percent_used()
    }
}

pub trait ProviderCatalog: Send + Sync {
    fn build_providers(&self, config: &AppConfig) -> Vec<Arc<dyn ProviderAdapter>>;
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDescriptor {
    pub id: String,
    pub display_name: String,
    pub source: DataSourceKind,
    pub supports_credentials: bool,
}

impl ProviderDescriptor {
    pub fn from_adapter(adapter: &dyn ProviderAdapter) -> Self {
        Self {
            id: adapter.id().to_string(),
            display_name: adapter.display_name().to_string(),
            source: adapter.source(),
            supports_credentials: adapter.supports_credentials(),
        }
    }
}
