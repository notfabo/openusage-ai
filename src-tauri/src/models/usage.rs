#![allow(dead_code)]

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceKind {
    Mock,
    Live,
    Cache,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageUnit {
    Requests,
    Tokens,
    Usd,
    Credits,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaWindow {
    Day,
    Month,
    BillingCycle,
    Custom,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderStatus {
    Ok,
    Warning,
    Error,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageQuota {
    pub unit: UsageUnit,
    pub window: QuotaWindow,
    pub used: f64,
    pub limit: Option<f64>,
    pub reset_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsageCard {
    pub provider_id: String,
    pub provider_name: String,
    pub plan_name: String,
    pub source: DataSourceKind,
    pub status: ProviderStatus,
    pub percent_used: Option<u8>,
    pub quota: UsageQuota,
    pub subtitle: Option<String>,
    pub last_updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSnapshot {
    pub generated_at: String,
    pub providers: Vec<ProviderUsageCard>,
}

pub fn calculate_percent_used(quota: &UsageQuota) -> Option<u8> {
    let limit = quota.limit?;
    if limit <= 0.0 {
        return None;
    }

    let percent = ((quota.used / limit) * 100.0).round();
    Some(percent.clamp(0.0, 100.0) as u8)
}

impl ProviderUsageCard {
    pub fn normalize_percent_used(mut self) -> Self {
        self.percent_used = calculate_percent_used(&self.quota);
        self
    }
}
