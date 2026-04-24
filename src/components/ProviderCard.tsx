import type { ProviderUsageCard } from "../types/usage";
import { ProgressBar } from "./ProgressBar";

interface ProviderCardProps {
  provider: ProviderUsageCard;
}

function formatPercent(value: number | null) {
  if (value === null) {
    return "N/A";
  }

  return `${value}%`;
}

function formatNumber(value: number) {
  return new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 2 }).format(value);
}

function formatWindow(window: ProviderUsageCard["quota"]["window"]) {
  switch (window) {
    case "day":
      return "hoje";
    case "month":
      return "neste mes";
    case "billing_cycle":
      return "neste ciclo";
    case "custom":
      return "neste periodo";
    default:
      return "neste periodo";
  }
}

function buildUsageText(provider: ProviderUsageCard) {
  if (provider.subtitle) {
    return provider.subtitle;
  }

  const used = formatNumber(provider.quota.used);
  const unit = provider.quota.unit;

  if (provider.quota.limit === null) {
    return `${used} ${unit} usados ${formatWindow(provider.quota.window)} (mock)`;
  }

  const limit = formatNumber(provider.quota.limit);
  return `${used} de ${limit} ${unit} ${formatWindow(provider.quota.window)} (mock)`;
}

function formatDateTime(value?: string) {
  if (!value) {
    return "Atualizacao indisponivel";
  }

  return new Intl.DateTimeFormat("pt-BR", {
    dateStyle: "short",
    timeStyle: "short",
  }).format(new Date(value));
}

function getStatusLabel(status: ProviderUsageCard["status"]) {
  switch (status) {
    case "ok":
      return "ok";
    case "warning":
      return "warning";
    case "error":
      return "error";
    default:
      return "unknown";
  }
}

function getStatusClasses(status: ProviderUsageCard["status"]) {
  switch (status) {
    case "warning":
      return {
        card: "border-amber-200 bg-amber-50/50",
        badge: "border-amber-200 bg-amber-50 text-amber-700",
      };
    case "error":
      return {
        card: "border-rose-200 bg-rose-50/40",
        badge: "border-rose-200 bg-rose-50 text-rose-700",
      };
    case "ok":
      return {
        card: "border-emerald-200 bg-white/90",
        badge: "border-emerald-200 bg-emerald-50 text-emerald-700",
      };
    default:
      return {
        card: "border-slate-200 bg-white/90",
        badge: "border-slate-200 bg-slate-50 text-slate-700",
      };
  }
}

export function ProviderCard({ provider }: ProviderCardProps) {
  const statusClasses = getStatusClasses(provider.status);

  return (
    <article
      className={`rounded-3xl border p-5 shadow-[0_18px_45px_-30px_rgba(15,23,42,0.45)] backdrop-blur ${statusClasses.card}`}
    >
      <div className="flex flex-col gap-2 sm:flex-row sm:items-start sm:justify-between">
        <div>
          <p className="text-lg font-semibold text-slate-950">{provider.providerName}</p>
          <p className="text-sm text-slate-500">Plano {provider.planName}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <div className="inline-flex w-fit rounded-full border border-sky-200 bg-sky-50 px-3 py-1 text-xs font-medium uppercase tracking-[0.2em] text-sky-700">
            {provider.source}
          </div>
          <div
            className={`inline-flex w-fit rounded-full border px-3 py-1 text-xs font-medium uppercase tracking-[0.2em] ${statusClasses.badge}`}
          >
            {getStatusLabel(provider.status)}
          </div>
        </div>
      </div>

      <div className="mt-4">
        <div className="mb-2 flex items-center justify-between text-sm text-slate-600">
          <span>Uso atual</span>
          <span className="font-semibold text-slate-900">{formatPercent(provider.percentUsed)}</span>
        </div>
        <ProgressBar value={provider.percentUsed} />
      </div>

      <div className="mt-4 flex flex-col gap-2 text-sm text-slate-600 sm:flex-row sm:items-center sm:justify-between">
        <p>{buildUsageText(provider)}</p>
        <p className="text-slate-500">Atualizado {formatDateTime(provider.lastUpdatedAt)}</p>
      </div>
    </article>
  );
}
