import type { ReactNode } from "react";

interface PanelShellProps {
  children: ReactNode;
  description?: string;
  eyebrow?: string;
  headerActions?: ReactNode;
  title?: string;
}

export function PanelShell({
  children,
  description = "Fase 6. Dados mockados, config local persistida e sem credenciais reais.",
  eyebrow = "OpenUsage AI",
  headerActions,
  title = "Painel inicial de uso",
}: PanelShellProps) {
  return (
    <main className="min-h-screen bg-[radial-gradient(circle_at_top,_rgba(56,189,248,0.18),_transparent_45%),linear-gradient(180deg,_#f8fafc_0%,_#eef2ff_100%)] px-5 py-10 text-slate-900">
      <section className="mx-auto max-w-3xl rounded-[32px] border border-white/70 bg-white/75 p-6 shadow-[0_30px_100px_-45px_rgba(15,23,42,0.6)] backdrop-blur xl:p-8">
        <div className="mb-6 flex flex-col gap-3 border-b border-slate-200 pb-5">
          <p className="text-xs font-semibold uppercase tracking-[0.28em] text-sky-700">{eyebrow}</p>
          <div className="flex flex-col gap-2 md:flex-row md:items-end md:justify-between">
            <div>
              <h1 className="text-3xl font-semibold tracking-tight text-slate-950">{title}</h1>
              <p className="mt-1 text-sm text-slate-600">{description}</p>
            </div>

            {headerActions ? <div>{headerActions}</div> : null}
          </div>
        </div>

        <div className="space-y-4">{children}</div>
      </section>
    </main>
  );
}
