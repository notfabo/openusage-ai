use std::{
    fs,
    path::PathBuf,
    sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard},
};

use tauri::{AppHandle, Manager, Runtime};

use crate::models::app_config::AppConfig;

const APP_CONFIG_FILE_NAME: &str = "app-config.json";

pub struct AppConfigService {
    path: PathBuf,
    config: RwLock<AppConfig>,
}

impl AppConfigService {
    pub fn new<R: Runtime>(app: &AppHandle<R>) -> Result<Self, String> {
        let path = resolve_config_path(app)?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("failed to create config directory: {error}"))?;
        }

        let config = if path.exists() {
            let raw_config = fs::read_to_string(&path)
                .map_err(|error| format!("failed to read app config file: {error}"))?;

            if raw_config.trim().is_empty() {
                let default_config = AppConfig::default();
                write_config_file(&path, &default_config)?;
                default_config
            } else {
                let parsed_config: AppConfig = serde_json::from_str(&raw_config)
                    .map_err(|error| format!("failed to parse app config file: {error}"))?;
                let original_config = parsed_config.clone();
                let sanitized_config = parsed_config.sanitized()?;

                if sanitized_config != original_config {
                    write_config_file(&path, &sanitized_config)?;
                }

                sanitized_config
            }
        } else {
            let default_config = AppConfig::default();
            write_config_file(&path, &default_config)?;
            default_config
        };

        Ok(Self {
            path,
            config: RwLock::new(config),
        })
    }

    pub fn get_config(&self) -> Result<AppConfig, String> {
        Ok(self.read_config()?.clone())
    }

    pub fn update_config(&self, next_config: AppConfig) -> Result<AppConfig, String> {
        let sanitized_config = next_config.sanitized()?;
        write_config_file(&self.path, &sanitized_config)?;
        *self.write_config()? = sanitized_config.clone();
        Ok(sanitized_config)
    }

    pub fn get_config_path(&self) -> String {
        self.path.to_string_lossy().to_string()
    }

    fn read_config(&self) -> Result<RwLockReadGuard<'_, AppConfig>, String> {
        self.config.read().map_err(lock_error)
    }

    fn write_config(&self) -> Result<RwLockWriteGuard<'_, AppConfig>, String> {
        self.config.write().map_err(lock_error)
    }
}

fn resolve_config_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let app_config_dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("failed to resolve app config directory: {error}"))?;

    Ok(app_config_dir.join(APP_CONFIG_FILE_NAME))
}

fn write_config_file(path: &PathBuf, config: &AppConfig) -> Result<(), String> {
    let serialized = serde_json::to_string_pretty(config)
        .map_err(|error| format!("failed to serialize app config: {error}"))?;

    fs::write(path, serialized).map_err(|error| format!("failed to write app config file: {error}"))
}

fn lock_error<T>(_: PoisonError<T>) -> String {
    "app config state lock poisoned".to_string()
}
