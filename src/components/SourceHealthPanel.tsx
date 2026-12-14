import {
  CircleCheck,
  CircleX,
  CloudOff,
  Database,
  ExternalLink,
  TriangleAlert,
} from "lucide-react";
import type { SourceHealth } from "../types";
import { formatAge, formatRelativeTime } from "../services/format";
import { useNow } from "../hooks/useNow";
import { api } from "../services/api";
import { Panel, PanelHeader } from "./ui/Panel";

const statusConfig = {
  healthy: {
    label: "Healthy",
    icon: CircleCheck,
    dot: "bg-emerald-400",
    text: "text-emerald-300",
  },
  stale: {
    label: "Cached",
    icon: TriangleAlert,
    dot: "bg-amber-400",
    text: "text-amber-300",
  },
  error: {
    label: "Unavailable",
    icon: CircleX,
    dot: "bg-rose-400",
    text: "text-rose-300",
  },
  unavailable: {
    label: "No cache",
    icon: CloudOff,
    dot: "bg-zinc-500",
    text: "text-zinc-400",
  },
} as const;

export function SourceHealthPanel({
  health,
  compact = false,
}: {
  health: SourceHealth[];
  compact?: boolean;
}) {
  const now = useNow();
  const liveAge = (timestamp: string | null) => {
    if (!timestamp) return null;
    const parsed = Date.parse(timestamp);
    if (Number.isNaN(parsed)) return null;
    return Math.max(0, Math.floor((now - parsed) / 1000));
  };
  return (
    <Panel>
      <PanelHeader
        title="Data source health"
        subtitle="Live public sources, with cache age when unavailable"
        icon={Database}
      />
      <div className="divide-y divide-white/[0.05]">
        {health.map((source) => {
          const config = statusConfig[source.status];
          const Icon = config.icon;
          return (
            <div key={source.source} className="flex items-start gap-3 px-5 py-3.5">
              <span className={`mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full ${config.dot}`} />
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                  <span className="text-xs font-medium text-zinc-200">
                    {source.label}
                  </span>
                  <span
                    className={`inline-flex items-center gap-1 text-[10px] ${config.text}`}
                  >
                    <Icon size={10} />
                    {config.label}
                  </span>
                  {source.item_count != null ? (
                    <span className="text-[10px] text-zinc-600">
                      {source.item_count} items
                    </span>
                  ) : null}
                </div>
                <p className="mt-0.5 text-[11px] text-zinc-500">
                  {source.last_success_at
                    ? `Last success ${formatRelativeTime(source.last_success_at, now)} (${formatAge(liveAge(source.last_success_at))} old)`
                    : "No successful fetch cached"}
                </p>
                {!compact && source.message ? (
                  <p className="mt-1 line-clamp-2 text-[11px] leading-4 text-zinc-600">
                    {source.message}
                  </p>
                ) : null}
              </div>
              <button
                type="button"
                aria-label={`Open ${source.label}`}
                onClick={() => void api.openSourceUrl(source.url).catch(() => undefined)}
                className="mt-0.5 rounded-md p-1 text-zinc-600 transition-colors hover:bg-white/[0.05] hover:text-zinc-300"
              >
                <ExternalLink size={12} />
              </button>
            </div>
          );
        })}
      </div>
    </Panel>
  );
}
