import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";

import type { UsageSnapshot } from "../types/usage";

interface UsageStoreState {
  snapshot: UsageSnapshot | null;
  isLoading: boolean;
  error: string | null;
  loadUsageSnapshot: () => Promise<void>;
  refresh: () => Promise<void>;
}

async function loadSnapshot(
  set: (partial: Partial<UsageStoreState>) => void,
  get: () => UsageStoreState,
  forceRefresh: boolean,
) {
  if (get().isLoading) {
    return;
  }

  set({
    isLoading: true,
    error: null,
  });

  try {
    const snapshot = await invoke<UsageSnapshot>("get_usage_snapshot", {
      forceRefresh,
    });
    set({
      snapshot,
      isLoading: false,
      error: null,
    });
  } catch (error) {
    const message =
      error instanceof Error ? error.message : "Falha ao carregar snapshot do backend Tauri.";
    set({
      isLoading: false,
      error: message,
    });
  }
}

export const useUsageStore = create<UsageStoreState>((set, get) => ({
  snapshot: null,
  isLoading: false,
  error: null,
  loadUsageSnapshot: async () => {
    await loadSnapshot(set, get, false);
  },
  refresh: async () => {
    await loadSnapshot(set, get, true);
  },
}));
