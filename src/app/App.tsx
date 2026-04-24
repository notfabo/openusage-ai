import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

import { PanelShell } from "../components/PanelShell";
import { ProviderCard } from "../components/ProviderCard";
import { useUsageStore } from "../store/usage-store";
import { DEFAULT_APP_CONFIG, type AppConfig } from "../types/app-config";

const MIN_REFRESH_INTERVAL_MINUTES = 1;
const MAX_REFRESH_INTERVAL_MINUTES = 1440;
const MIN_LOCAL_API_PORT = 1024;
const MAX_LOCAL_API_PORT = 65535;

type AppView = "usage" | "settings";

function clampNumber(value: number, min: number, max: number) {
  if (Number.isNaN(value)) {
    return min;
  }

  return Math.min(Math.max(value, min), max);
}

function areConfigsEqual(left: AppConfig | null, right: AppConfig | null) {
  return JSON.stringify(left) === JSON.stringify(right);
}

function App() {
  const [activeView, setActiveView] = useState<AppView>("usage");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [draftConfig, setDraftConfig] = useState<AppConfig>(DEFAULT_APP_CONFIG);
  const [configPath, setConfigPath] = useState("");
  const [configError, setConfigError] = useState<string | null>(null);
  const [configStatus, setConfigStatus] = useState<string | null>(null);
  const [isConfigLoading, setIsConfigLoading] = useState(true);
  const [isSavingConfig, setIsSavingConfig] = useState(false);
  const refreshTimerRef = useRef<number | null>(null);

  const snapshot = useUsageStore((state) => state.snapshot);
  const isLoading = useUsageStore((state) => state.isLoading);
  const error = useUsageStore((state) => state.error);
  const loadUsageSnapshot = useUsageStore((state) => state.loadUsageSnapshot);
  const refresh = useUsageStore((state) => state.refresh);

  useEffect(() => {
    void loadUsageSnapshot();
  }, [loadUsageSnapshot]);

  useEffect(() => {
    let isCancelled = false;

    async function loadConfig() {
      setIsConfigLoading(true);
      setConfigError(null);

      try {
        const [loadedConfig, loadedConfigPath] = await Promise.all([
          invoke<AppConfig>("get_app_config"),
          invoke<string>("get_app_config_path"),
        ]);

        if (isCancelled) {
          return;
        }

        setConfig(loadedConfig);
        setDraftConfig(loadedConfig);
        setConfigPath(loadedConfigPath);
      } catch (loadError) {
        if (isCancelled) {
          return;
        }

        const message =
          loadError instanceof Error
            ? loadError.message
            : "Falha ao carregar configuracao local do app.";
        setConfigError(message);
      } finally {
        if (!isCancelled) {
          setIsConfigLoading(false);
        }
      }
    }

    void loadConfig();

    return () => {
      isCancelled = true;
    };
  }, []);

  useEffect(() => {
    if (refreshTimerRef.current !== null) {
      window.clearInterval(refreshTimerRef.current);
      refreshTimerRef.current = null;
    }

    if (!config) {
      return;
    }

    refreshTimerRef.current = window.setInterval(() => {
      void refresh();
    }, config.refreshIntervalMinutes * 60_000);

    return () => {
      if (refreshTimerRef.current !== null) {
        window.clearInterval(refreshTimerRef.current);
        refreshTimerRef.current = null;
      }
    };
  }, [config, refresh]);

  const hasUnsavedConfigChanges = config !== null && !areConfigsEqual(config, draftConfig);

  async function saveConfig() {
    setIsSavingConfig(true);
    setConfigError(null);
    setConfigStatus(null);

    try {
      const nextConfig: AppConfig = {
        ...draftConfig,
        refreshIntervalMinutes: clampNumber(
          draftConfig.refreshIntervalMinutes,
          MIN_REFRESH_INTERVAL_MINUTES,
          MAX_REFRESH_INTERVAL_MINUTES,
        ),
        localApiPort: clampNumber(
          draftConfig.localApiPort,
          MIN_LOCAL_API_PORT,
          MAX_LOCAL_API_PORT,
        ),
        codexProviderEnabled: draftConfig.codexProviderEnabled,
      };

      const savedConfig = await invoke<AppConfig>("update_app_config", {
        config: nextConfig,
      });

      setConfig(savedConfig);
      setDraftConfig(savedConfig);
      await refresh();
      setConfigStatus("Configuracao salva no arquivo local.");
    } catch (saveError) {
      const message =
        saveError instanceof Error ? saveError.message : "Falha ao salvar configuracao local.";
      setConfigError(message);
    } finally {
      setIsSavingConfig(false);
    }
  }

  return (
    <PanelShell
      description={
        activeView === "usage"
          ? "Painel focado em OpenAI Codex usage, com cache local, refresh manual e refresh automatico."
          : "Settings minimos para refresh, API local e foco no provider OpenAI Codex."
      }
      headerActions={
        <div className="inline-flex rounded-full border border-slate-200 bg-white p-1 shadow-sm">
          <button
            className={`rounded-full px-3 py-2 text-sm font-medium transition ${
              activeView === "usage"
                ? "bg-slate-950 text-white"
                : "text-slate-600 hover:bg-slate-100"
            }`}
            onClick={() => {
              setActiveView("usage");
            }}
            type="button"
          >
            Usage
          </button>
          <button
            className={`rounded-full px-3 py-2 text-sm font-medium transition ${
              activeView === "settings"
                ? "bg-slate-950 text-white"
                : "text-slate-600 hover:bg-slate-100"
            }`}
            onClick={() => {
              setActiveView("settings");
            }}
            type="button"
          >
            Settings
          </button>
        </div>
      }
      title={activeView === "usage" ? "Painel de uso do Codex" : "Settings locais"}
    >
      {activeView === "usage" ? (
        <>
          <div className="flex flex-col gap-3 rounded-2xl border border-slate-200 bg-slate-50/80 p-4 text-sm text-slate-600 sm:flex-row sm:items-center sm:justify-between">
            <div>
              <p className="font-medium text-slate-900">Snapshot atual</p>
              <p>
                {snapshot?.generatedAt
                  ? `Gerado em ${new Intl.DateTimeFormat("pt-BR", {
                      dateStyle: "short",
                      timeStyle: "short",
                    }).format(new Date(snapshot.generatedAt))}`
                  : "Nenhum snapshot carregado ainda."}
              </p>
              <p className="mt-1 text-xs text-slate-500">
                Refresh automatico:{" "}
                {config
                  ? `a cada ${config.refreshIntervalMinutes} min`
                  : "carregando configuracao..."}
              </p>
            </div>

            <button
              className="inline-flex w-fit items-center justify-center rounded-full bg-slate-950 px-4 py-2 text-sm font-medium text-white transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-300"
              disabled={isLoading}
              onClick={() => {
                void refresh();
              }}
              type="button"
            >
              {isLoading ? "Carregando..." : "Recarregar snapshot"}
            </button>
          </div>

          {error ? (
            <div className="rounded-2xl border border-rose-200 bg-rose-50 p-4 text-sm text-rose-700">
              Falha ao carregar dados do backend: {error}
            </div>
          ) : null}

          {!error && isLoading && !snapshot ? (
            <div className="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-600">
              Carregando providers...
            </div>
          ) : null}

          {!error && !isLoading && snapshot?.providers.length === 0 ? (
            <div className="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-600">
              Nenhum provider interno habilitado.
            </div>
          ) : null}

          {snapshot?.providers.map((provider) => (
            <ProviderCard key={provider.providerId} provider={provider} />
          ))}
        </>
      ) : (
        <>
          <div className="rounded-2xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-800">
            Mudancas da API local exigem reiniciar o app. Isso vale para `localApiEnabled` e
            `localApiPort`.
          </div>

          {configError ? (
            <div className="rounded-2xl border border-rose-200 bg-rose-50 p-4 text-sm text-rose-700">
              {configError}
            </div>
          ) : null}

          {configStatus ? (
            <div className="rounded-2xl border border-emerald-200 bg-emerald-50 p-4 text-sm text-emerald-700">
              {configStatus}
            </div>
          ) : null}

          <div className="rounded-2xl border border-slate-200 bg-white p-5">
            <div className="mb-4 flex items-center justify-between gap-3">
              <div>
                <h2 className="text-lg font-semibold text-slate-950">Configuracao do app</h2>
                <p className="text-sm text-slate-600">
                  Arquivo local:{" "}
                  <span className="break-all font-mono text-xs text-slate-500">{configPath}</span>
                </p>
              </div>

              <button
                className="inline-flex w-fit items-center justify-center rounded-full bg-slate-950 px-4 py-2 text-sm font-medium text-white transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-300"
                disabled={isConfigLoading || isSavingConfig || !hasUnsavedConfigChanges}
                onClick={() => {
                  void saveConfig();
                }}
                type="button"
              >
                {isSavingConfig ? "Salvando..." : "Salvar settings"}
              </button>
            </div>

            {isConfigLoading ? (
              <div className="rounded-2xl border border-slate-200 bg-slate-50 p-4 text-sm text-slate-600">
                Carregando configuracao local...
              </div>
            ) : (
              <div className="space-y-5">
                <section className="space-y-4 rounded-2xl border border-slate-200 bg-slate-50/80 p-4">
                  <div>
                    <h3 className="font-medium text-slate-950">Atualizacao automatica</h3>
                    <p className="text-sm text-slate-600">
                      Controla refresh automatico do snapshot, sem remover refresh manual.
                    </p>
                  </div>

                  <label className="flex flex-col gap-2 text-sm text-slate-700">
                    <span>refreshIntervalMinutes</span>
                    <input
                      className="rounded-2xl border border-slate-300 bg-white px-3 py-2 outline-none transition focus:border-sky-500"
                      max={MAX_REFRESH_INTERVAL_MINUTES}
                      min={MIN_REFRESH_INTERVAL_MINUTES}
                      onChange={(event) => {
                        const nextValue = clampNumber(
                          Number(event.target.value),
                          MIN_REFRESH_INTERVAL_MINUTES,
                          MAX_REFRESH_INTERVAL_MINUTES,
                        );

                        setDraftConfig((current) => ({
                          ...current,
                          refreshIntervalMinutes: nextValue,
                        }));
                        setConfigStatus(null);
                      }}
                      type="number"
                      value={draftConfig.refreshIntervalMinutes}
                    />
                  </label>
                </section>

                <section className="space-y-4 rounded-2xl border border-slate-200 bg-slate-50/80 p-4">
                  <div>
                    <h3 className="font-medium text-slate-950">API local</h3>
                    <p className="text-sm text-slate-600">
                      Bind sempre em `127.0.0.1`. Porta so aplica depois de reiniciar.
                    </p>
                  </div>

                  <label className="flex items-center gap-3 text-sm text-slate-700">
                    <input
                      checked={draftConfig.localApiEnabled}
                      onChange={(event) => {
                        setDraftConfig((current) => ({
                          ...current,
                          localApiEnabled: event.target.checked,
                        }));
                        setConfigStatus(null);
                      }}
                      type="checkbox"
                    />
                    <span>localApiEnabled</span>
                  </label>

                  <label className="flex flex-col gap-2 text-sm text-slate-700">
                    <span>localApiPort</span>
                    <input
                      className="rounded-2xl border border-slate-300 bg-white px-3 py-2 outline-none transition focus:border-sky-500"
                      max={MAX_LOCAL_API_PORT}
                      min={MIN_LOCAL_API_PORT}
                      onChange={(event) => {
                        const nextValue = clampNumber(
                          Number(event.target.value),
                          MIN_LOCAL_API_PORT,
                          MAX_LOCAL_API_PORT,
                        );

                        setDraftConfig((current) => ({
                          ...current,
                          localApiPort: nextValue,
                        }));
                        setConfigStatus(null);
                      }}
                      type="number"
                      value={draftConfig.localApiPort}
                    />
                  </label>
                </section>

                <section className="space-y-4 rounded-2xl border border-slate-200 bg-slate-50/80 p-4">
                  <div>
                    <h3 className="font-medium text-slate-950">Codex</h3>
                    <p className="text-sm text-slate-600">
                      O app esta focado em OpenAI Codex usage. Quando houver uma fonte oficial ou
                      suportada, os dados reais vao entrar por este provider.
                    </p>
                  </div>

                  <label className="flex items-center gap-3 text-sm text-slate-700">
                    <input
                      checked={draftConfig.codexProviderEnabled}
                      onChange={(event) => {
                        setDraftConfig((current) => ({
                          ...current,
                          codexProviderEnabled: event.target.checked,
                        }));
                        setConfigStatus(null);
                      }}
                      type="checkbox"
                    />
                    <span>codexProviderEnabled</span>
                  </label>

                  <div className="rounded-2xl border border-dashed border-slate-300 bg-white p-4 text-sm text-slate-600">
                    OpenAI Platform Usage API nao mede uso do Codex via ChatGPT/VSCode extension.
                    Enquanto nao houver fonte oficial configurada, o app mostra um provider
                    informativo para OpenAI Codex sem usar scraping, auth.json ou credenciais
                    sensiveis.
                  </div>
                </section>
              </div>
            )}
          </div>
        </>
      )}
    </PanelShell>
  );
}

export default App;
