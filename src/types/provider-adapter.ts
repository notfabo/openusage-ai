import type { ProviderUsageCard } from "./usage";

export interface ProviderAdapterContext {
  now: string;
  signal?: AbortSignal;
}

export interface ProviderAdapter {
  readonly id: string;
  readonly displayName: string;
  readonly source: "mock" | "live";
  readonly supports: {
    credentials: boolean;
  };
  fetchUsage(context: ProviderAdapterContext): Promise<ProviderUsageCard>;
}
