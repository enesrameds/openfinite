import { Cloud, CloudOff, Clock3 } from "lucide-react";
import type { PageKey } from "../types";
import { useAppStore } from "../stores/appStore";
import { formatRelativeTime } from "../services/format";
import { useNow } from "../hooks/useNow";
import { SyncButton } from "../components/SyncButton";

const pageMeta: Record<PageKey, { title: string; subtitle: string }> = {
  overview: {
    title: "Overview",
    subtitle: "A live read on the OpenCode Go model catalog",
  },
  unlimited: {
    title: "Unlimited models",
    subtitle: "Only models with explicit unlimited evidence",
  },
  free: {
    title: "Free models",
    subtitle: "Free pricing, separated from unlimited usage",
  },
  models: {
    title: "All models",
    subtitle: "Search, filter and inspect every discovered model",
  },
  changes: {
    title: "Changes",
    subtitle: "A persisted timeline of catalog and status changes",
  },
  settings: {
    title: "Settings",
    subtitle: "Synchronization, notifications and desktop behavior",
  },
};

export function Topbar() {
  const page = useAppStore((state) => state.page);
  const dashboard = useAppStore((state) => state.dashboard);
  const now = useNow();
  const meta = pageMeta[page];

  return (
    <header className="flex h-[68px] shrink-0 items-center justify-between gap-4 border-b border-white/[0.06] px-7">
      <div className="min-w-0">
        <h1 className="truncate text-[15px] font-semibold tracking-tight text-zinc-100">
          {meta.title}
        </h1>
        <p className="mt-0.5 truncate text-[11px] text-zinc-500">{meta.subtitle}</p>
      </div>
      <div className="flex shrink-0 items-center gap-3">
        {dashboard ? (
          <div className="hidden items-center gap-2 text-[10px] text-zinc-500 lg:flex">
            {dashboard.freshness.stale ? (
              <CloudOff size={12} className="text-amber-300" />
            ) : (
              <Cloud size={12} className="text-emerald-300" />
            )}
            <span>
              {dashboard.last_sync?.last_success_at
                ? `Synced ${formatRelativeTime(dashboard.last_sync.last_success_at, now)}`
                : "Not synced"}
            </span>
            {dashboard.freshness.stale ? (
              <span className="rounded border border-amber-400/20 bg-amber-400/[0.06] px-1.5 py-0.5 text-amber-200/80">
                Cached
              </span>
            ) : null}
          </div>
        ) : (
          <span className="hidden items-center gap-1.5 text-[10px] text-zinc-600 lg:flex">
            <Clock3 size={12} /> Waiting for first sync
          </span>
        )}
        <SyncButton />
      </div>
    </header>
  );
}
