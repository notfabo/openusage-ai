use std::sync::Arc;

use crate::{
    models::app_config::AppConfig,
    providers::{
        adapter::{ProviderAdapter, ProviderCatalog, ProviderDescriptor},
        openai_codex::OpenAiCodexProviderCatalog,
    },
    services::app_config_service::AppConfigService,
};

pub struct ProviderRegistry {
    config_service: Arc<AppConfigService>,
    catalogs: Vec<Arc<dyn ProviderCatalog>>,
}

impl ProviderRegistry {
    pub fn new(config_service: Arc<AppConfigService>) -> Self {
        let mut registry = Self {
            config_service,
            catalogs: Vec::new(),
        };

        registry.register_catalog(Arc::new(OpenAiCodexProviderCatalog));
        registry
    }

    pub fn register_catalog(&mut self, catalog: Arc<dyn ProviderCatalog>) {
        self.catalogs.push(catalog);
    }

    #[allow(dead_code)]
    pub fn list_providers(&self) -> Result<Vec<ProviderDescriptor>, String> {
        let providers = self.get_providers()?;
        Ok(providers
            .iter()
            .map(|provider| ProviderDescriptor::from_adapter(provider.as_ref()))
            .collect())
    }

    pub fn get_providers(&self) -> Result<Vec<Arc<dyn ProviderAdapter>>, String> {
        let config = self.config_service.get_config()?;
        Ok(self.build_providers(&config))
    }

    pub fn get_app_config(&self) -> Result<AppConfig, String> {
        self.config_service.get_config()
    }

    fn build_providers(&self, config: &AppConfig) -> Vec<Arc<dyn ProviderAdapter>> {
        self.catalogs
            .iter()
            .flat_map(|catalog| catalog.build_providers(config))
            .collect()
    }
}
