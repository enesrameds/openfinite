import type { ReactNode } from "react";

export type BadgeTone =
  | "neutral"
  | "violet"
  | "green"
  | "amber"
  | "red"
  | "blue"
  | "pink";

const toneClasses: Record<BadgeTone, string> = {
  neutral: "border-white/10 bg-white/[0.04] text-zinc-400",
  violet: "border-violet-400/25 bg-violet-400/10 text-violet-200",
  green: "border-emerald-400/25 bg-emerald-400/10 text-emerald-200",
  amber: "border-amber-400/25 bg-amber-400/10 text-amber-200",
  red: "border-rose-400/25 bg-rose-400/10 text-rose-200",
  blue: "border-sky-400/25 bg-sky-400/10 text-sky-200",
  pink: "border-pink-400/25 bg-pink-400/10 text-pink-200",
};

export function Badge({
  children,
  tone = "neutral",
  icon: Icon,
  title,
  className = "",
}: {
  children: ReactNode;
  tone?: BadgeTone;
  icon?: React.ComponentType<{ size?: number; className?: string }>;
  title?: string;
  className?: string;
}) {
  return (
    <span
      title={title}
      className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 text-[11px] font-medium leading-5 tracking-tight ${toneClasses[tone]} ${className}`}
    >
      {Icon ? <Icon size={11} /> : null}
      {children}
    </span>
  );
}
