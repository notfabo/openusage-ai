use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    models::{
        app_config::AppConfig,
        usage::{
            DataSourceKind, ProviderStatus, ProviderUsageCard, QuotaWindow, UsageQuota, UsageUnit,
        },
    },
    providers::adapter::{ProviderAdapter, ProviderCatalog, ProviderFetchContext},
};

pub struct OpenAiCodexProviderCatalog;

pub struct OpenAiCodexProviderAdapter;

impl ProviderCatalog for OpenAiCodexProviderCatalog {
    fn build_providers(&self, config: &AppConfig) -> Vec<Arc<dyn ProviderAdapter>> {
        if !config.codex_provider_enabled {
            return Vec::new();
        }

        vec![Arc::new(OpenAiCodexProviderAdapter) as Arc<dyn ProviderAdapter>]
    }
}

#[async_trait]
impl ProviderAdapter for OpenAiCodexProviderAdapter {
    fn id(&self) -> &str {
        "openai-codex"
    }

    fn display_name(&self) -> &str {
        "OpenAI Codex"
    }

    fn source(&self) -> DataSourceKind {
        DataSourceKind::Mock
    }

    fn supports_credentials(&self) -> bool {
        false
    }

    async fn fetch_usage(
        &self,
        context: &ProviderFetchContext<'_>,
    ) -> Result<ProviderUsageCard, String> {
        Ok(ProviderUsageCard {
            provider_id: self.id().to_string(),
            provider_name: self.display_name().to_string(),
            plan_name: "ChatGPT / Codex".to_string(),
            source: self.source(),
            status: ProviderStatus::Unknown,
            percent_used: None,
            quota: UsageQuota {
                unit: UsageUnit::Requests,
                window: QuotaWindow::Custom,
                used: 0.0,
                limit: None,
                reset_at: None,
            },
            subtitle: Some(
                "OpenAI Platform Usage API does not measure Codex usage via ChatGPT or the VSCode extension. Official Codex tracking support is still pending."
                    .to_string(),
            ),
            last_updated_at: Some(context.generated_at.to_string()),
        }
        .normalize_percent_used())
    }
}
