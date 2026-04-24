export type DataSourceKind = "mock" | "live" | "cache";
export type UsageUnit = "requests" | "tokens" | "usd" | "credits";
export type QuotaWindow = "day" | "month" | "billing_cycle" | "custom";
export type ProviderStatus = "ok" | "warning" | "error" | "unknown";

export interface UsageQuota {
  unit: UsageUnit;
  window: QuotaWindow;
  used: number;
  limit: number | null;
  resetAt?: string | null;
}

export interface ProviderUsageCard {
  providerId: string;
  providerName: string;
  planName: string;
  source: DataSourceKind;
  status: ProviderStatus;
  percentUsed: number | null;
  quota: UsageQuota;
  subtitle?: string;
  lastUpdatedAt?: string;
}

export interface UsageSnapshot {
  generatedAt: string;
  providers: ProviderUsageCard[];
}
