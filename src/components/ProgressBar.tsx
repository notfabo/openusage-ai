interface ProgressBarProps {
  value: number | null;
}

export function ProgressBar({ value }: ProgressBarProps) {
  const normalizedValue = value === null ? 0 : Math.max(0, Math.min(100, value));

  return (
    <div
      aria-label="Usage progress"
      aria-valuemax={100}
      aria-valuemin={0}
      aria-valuenow={value ?? 0}
      className="h-3 w-full overflow-hidden rounded-full bg-slate-200"
      role="progressbar"
    >
      <div
        className="h-full rounded-full bg-gradient-to-r from-sky-500 via-cyan-500 to-emerald-500 transition-[width] duration-300"
        style={{ width: `${normalizedValue}%` }}
      />
    </div>
  );
}
