import type { ReactNode } from "react";

export function StatCard({
  label,
  value,
  hint,
  icon: Icon,
  accent = "violet",
  onClick,
}: {
  label: string;
  value: ReactNode;
  hint?: string;
  icon: React.ComponentType<{ size?: number; className?: string }>;
  accent?: "violet" | "green" | "amber" | "blue" | "neutral" | "pink";
  onClick?: () => void;
}) {
  const accents: Record<string, string> = {
    violet: "text-violet-300 bg-violet-400/10 border-violet-400/20",
    green: "text-emerald-300 bg-emerald-400/10 border-emerald-400/20",
    amber: "text-amber-300 bg-amber-400/10 border-amber-400/20",
    blue: "text-sky-300 bg-sky-400/10 border-sky-400/20",
    neutral: "text-zinc-300 bg-white/[0.05] border-white/10",
    pink: "text-pink-300 bg-pink-400/10 border-pink-400/20",
  };
  const Wrapper = onClick ? "button" : "div";
  return (
    <Wrapper
      onClick={onClick}
      className={`group relative overflow-hidden rounded-2xl border border-white/[0.07] bg-white/[0.025] p-4 text-left transition-colors ${
        onClick ? "hover:border-violet-400/25 hover:bg-white/[0.04]" : ""
      }`}
    >
      <div className="flex items-start justify-between gap-3">
        <span className="text-xs font-medium text-zinc-500">{label}</span>
        <span
          className={`flex h-7 w-7 items-center justify-center rounded-lg border ${accents[accent]}`}
        >
          <Icon size={14} />
        </span>
      </div>
      <div className="mt-3 text-2xl font-semibold tracking-tight text-zinc-100">
        {value}
      </div>
      {hint ? <div className="mt-1 text-[11px] text-zinc-500">{hint}</div> : null}
      <div className="pointer-events-none absolute -bottom-12 -right-10 h-24 w-24 rounded-full bg-violet-500/[0.05] blur-2xl transition-opacity group-hover:opacity-100" />
    </Wrapper>
  );
}
