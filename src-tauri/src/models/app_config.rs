use serde::{Deserialize, Serialize};

const DEFAULT_REFRESH_INTERVAL_MINUTES: u16 = 5;
const DEFAULT_LOCAL_API_PORT: u16 = 6736;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub refresh_interval_minutes: u16,
    pub local_api_enabled: bool,
    pub local_api_port: u16,
    pub codex_provider_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            refresh_interval_minutes: DEFAULT_REFRESH_INTERVAL_MINUTES,
            local_api_enabled: true,
            local_api_port: DEFAULT_LOCAL_API_PORT,
            codex_provider_enabled: true,
        }
    }
}

impl AppConfig {
    pub fn sanitized(self) -> Result<Self, String> {
        if !(1..=1440).contains(&self.refresh_interval_minutes) {
            return Err("refreshIntervalMinutes must be between 1 and 1440".to_string());
        }

        if !(1024..=65535).contains(&self.local_api_port) {
            return Err("localApiPort must be between 1024 and 65535".to_string());
        }

        Ok(self)
    }
}
