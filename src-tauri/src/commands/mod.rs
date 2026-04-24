use std::sync::Arc;

use tauri::State;

use crate::{
    models::{app_config::AppConfig, usage::UsageSnapshot},
    services::{app_config_service::AppConfigService, usage_service::UsageService},
};

#[tauri::command]
pub async fn get_usage_snapshot(
    force_refresh: Option<bool>,
    service: State<'_, Arc<UsageService>>,
) -> Result<UsageSnapshot, String> {
    service.get_usage_snapshot(force_refresh.unwrap_or(false)).await
}

#[tauri::command]
pub fn get_app_config(
    config_service: State<'_, Arc<AppConfigService>>,
) -> Result<AppConfig, String> {
    config_service.get_config()
}

#[tauri::command]
pub fn update_app_config(
    config: AppConfig,
    config_service: State<'_, Arc<AppConfigService>>,
) -> Result<AppConfig, String> {
    config_service.update_config(config)
}

#[tauri::command]
pub fn get_app_config_path(
    config_service: State<'_, Arc<AppConfigService>>,
) -> Result<String, String> {
    Ok(config_service.get_config_path())
}
