import {
  History,
  Infinity as InfinityIcon,
  LayoutDashboard,
  Settings,
  Sparkles,
  Table2,
} from "lucide-react";
import type { PageKey } from "../types";
import { useAppStore } from "../stores/appStore";
import { formatRelativeTime } from "../services/format";
import { useNow } from "../hooks/useNow";

const navItems: Array<{
  key: PageKey;
  label: string;
  icon: React.ComponentType<{ size?: number; className?: string }>;
}> = [
  { key: "overview", label: "Overview", icon: LayoutDashboard },
  { key: "unlimited", label: "Unlimited", icon: InfinityIcon },
  { key: "free", label: "Free models", icon: Sparkles },
  { key: "models", label: "All models", icon: Table2 },
  { key: "changes", label: "Changes", icon: History },
];

export function Sidebar() {
  const page = useAppStore((state) => state.page);
  const setPage = useAppStore((state) => state.setPage);
  const dashboard = useAppStore((state) => state.dashboard);
  const appInfo = useAppStore((state) => state.appInfo);
  const now = useNow();

  const counts: Partial<Record<PageKey, number>> = {
    unlimited: dashboard?.summary.unlimited_models,
    free: dashboard?.summary.free_models,
    models: dashboard?.summary.total_models,
  };

  const healthySources =
    dashboard?.source_health.filter((source) => source.status === "healthy").length ?? 0;
  const totalSources = dashboard?.source_health.length ?? 0;

  return (
    <aside className="flex h-full w-[232px] shrink-0 flex-col border-r border-white/[0.06] bg-[#0a090e]/80">
      <div className="flex items-center gap-3 px-5 pb-5 pt-5">
        <span className="relative flex h-9 w-9 items-center justify-center overflow-hidden rounded-xl border border-violet-400/25 bg-gradient-to-br from-violet-500/30 to-fuchsia-500/10 text-violet-200 shadow-[0_0_24px_-6px_rgba(139,92,246,0.6)]">
          <InfinityIcon size={20} strokeWidth={1.8} />
        </span>
        <div>
          <div className="text-sm font-semibold tracking-tight text-zinc-100">
            OpenFinite
          </div>
          <div className="text-[10px] text-zinc-600">Model intelligence</div>
        </div>
      </div>

      <nav className="flex-1 px-3">
        <div className="px-2 pb-1.5 pt-2 text-[9px] font-medium uppercase tracking-[0.14em] text-zinc-600">
          Monitor
        </div>
        <div className="space-y-0.5">
          {navItems.map((item) => {
            const active = page === item.key;
            return (
              <button
                key={item.key}
                type="button"
                onClick={() => setPage(item.key)}
                className={`group flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-xs transition-colors ${
                  active
                    ? "bg-violet-400/[0.09] text-violet-100"
                    : "text-zinc-500 hover:bg-white/[0.035] hover:text-zinc-200"
                }`}
              >
                <item.icon
                  size={15}
                  className={active ? "text-violet-300" : "text-zinc-600 group-hover:text-zinc-400"}
                />
                <span className="flex-1">{item.label}</span>
                {counts[item.key] != null ? (
                  <span
                    className={`rounded px-1.5 py-0.5 text-[10px] tabular-nums ${
                      active
                        ? "bg-violet-400/15 text-violet-200"
                        : "bg-white/[0.04] text-zinc-600"
                    }`}
                  >
                    {counts[item.key]}
                  </span>
                ) : null}
              </button>
            );
          })}
        </div>

        <div className="px-2 pb-1.5 pt-5 text-[9px] font-medium uppercase tracking-[0.14em] text-zinc-600">
          System
        </div>
        <button
          type="button"
          onClick={() => setPage("settings")}
          className={`group flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-xs transition-colors ${
            page === "settings"
              ? "bg-violet-400/[0.09] text-violet-100"
              : "text-zinc-500 hover:bg-white/[0.035] hover:text-zinc-200"
          }`}
        >
          <Settings
            size={15}
            className={page === "settings" ? "text-violet-300" : "text-zinc-600"}
          />
          Settings
        </button>
      </nav>

      <div className="m-3 rounded-xl border border-white/[0.06] bg-white/[0.02] p-3">
        <div className="flex items-center gap-2">
          <span
            className={`h-1.5 w-1.5 rounded-full ${
              dashboard?.freshness.stale
                ? "bg-amber-400"
                : dashboard
                  ? "bg-emerald-400"
                  : "bg-zinc-600"
            }`}
          />
          <span className="text-[10px] font-medium text-zinc-400">
            {dashboard?.freshness.stale
              ? "Data may be stale"
              : dashboard
                ? "Sources connected"
                : "Waiting for data"}
          </span>
        </div>
        <p className="mt-1 text-[10px] leading-4 text-zinc-600">
          {dashboard?.last_sync?.last_success_at
            ? `Last sync ${formatRelativeTime(dashboard.last_sync.last_success_at, now)}`
            : "No successful sync yet"}
        </p>
        <div className="mt-2 flex items-center justify-between text-[9px] text-zinc-600">
          <span>
            {healthySources}/{totalSources} sources healthy
          </span>
          <span>v{appInfo?.version ?? "0.1.0"}</span>
        </div>
      </div>
    </aside>
  );
}
