import { useEffect, useState } from "react";
import {
  ArrowUpRight,
  Grid2x2,
  Infinity as InfinityIcon,
  Layers,
  LockKeyhole,
  RefreshCw,
  Sparkles,
  Unlock,
  X,
} from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { useManualSync } from "../hooks/useSync";
import { useNow } from "../hooks/useNow";
import { api, errorMessage } from "../services/api";
import { formatRelativeTime } from "../services/format";
import { Spinner } from "../components/ui/Spinner";

type Region = "top_left" | "top_right" | "bottom_left" | "bottom_right";

const regions: Array<{ key: Region; label: string; short: string }> = [
  { key: "top_left", label: "Top left", short: "TL" },
  { key: "top_right", label: "Top right", short: "TR" },
  { key: "bottom_left", label: "Bottom left", short: "BL" },
  { key: "bottom_right", label: "Bottom right", short: "BR" },
];

export function WidgetApp() {
  const dashboard = useAppStore((state) => state.dashboard);
  const loading = useAppStore((state) => state.loading);
  const error = useAppStore((state) => state.error);
  const syncing = useAppStore((state) => state.syncing);
  const progress = useAppStore((state) => state.progress);
  const now = useNow();
  const sync = useManualSync();
  const [locked, setLocked] = useState(false);
  const [snapOpen, setSnapOpen] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  useEffect(() => {
    document.documentElement.classList.add("widget-window");
    return () => document.documentElement.classList.remove("widget-window");
  }, []);

  useEffect(() => {
    if (dashboard) setLocked(dashboard.settings.widgetLocked);
  }, [dashboard?.settings.widgetLocked]);

  const unlimited =
    dashboard?.models.filter((model) => model.usage.status === "unlimited") ?? [];
  const healthySources =
    dashboard?.source_health.filter((source) => source.status === "healthy").length ?? 0;
  const totalSources = dashboard?.source_health.length ?? 0;

  const toggleLock = () => {
    const next = !locked;
    setLocked(next);
    if (next) setSnapOpen(false);
    void api
      .setWidgetLocked(next)
      .catch((reason) => {
        setLocked(!next);
        setActionError(errorMessage(reason));
      });
  };

  const snap = (region: Region) => {
    setSnapOpen(false);
    setLocked(true);
    void api.snapWidget(region).catch((reason) => setActionError(errorMessage(reason)));
  };

  return (
    <div className="h-screen w-screen overflow-hidden bg-transparent p-2 text-zinc-200">
      <div className="relative flex h-full flex-col overflow-hidden rounded-[18px] border border-white/[0.12] bg-[rgba(14,11,20,0.72)] shadow-[0_20px_60px_-20px_rgba(0,0,0,0.85)] backdrop-blur-2xl">
        <div className="pointer-events-none absolute -right-12 -top-16 h-40 w-40 rounded-full bg-violet-500/[0.18] blur-3xl" />
        <div className="pointer-events-none absolute -bottom-16 -left-12 h-32 w-32 rounded-full bg-fuchsia-500/[0.08] blur-3xl" />
        <div className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-white/20 to-transparent" />

        <header className="relative flex items-center gap-2 px-3 pb-1.5 pt-2.5">
          <div
            data-tauri-drag-region={locked ? "false" : "deep"}
            className="flex min-w-0 flex-1 items-center gap-2"
          >
            <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-lg border border-violet-400/25 bg-violet-500/15 text-violet-200">
              <InfinityIcon size={13} strokeWidth={2} />
            </span>
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span className="text-[11px] font-semibold tracking-tight text-zinc-100">
                  OpenFinite
                </span>
                {locked ? (
                  <LockKeyhole size={9} className="text-violet-300/80" />
                ) : null}
              </div>
              <div className="text-[8px] uppercase tracking-[0.16em] text-zinc-600">
                Desktop intelligence
              </div>
            </div>
          </div>
          <div className="flex items-center gap-0.5">
            <IconButton
              label="Snap to a region"
              active={snapOpen}
              onClick={() => setSnapOpen((open) => !open)}
            >
              <Grid2x2 size={11} />
            </IconButton>
            <IconButton
              label={locked ? "Unlock widget position" : "Lock widget position"}
              active={locked}
              onClick={toggleLock}
            >
              {locked ? <LockKeyhole size={11} /> : <Unlock size={11} />}
            </IconButton>
            <IconButton
              label="Open the main dashboard"
              onClick={() => void api.showMainWindow().catch(() => undefined)}
            >
              <ArrowUpRight size={11} />
            </IconButton>
            <IconButton
              label="Hide the widget"
              onClick={() =>
                void api
                  .hideWidget()
                  .catch((reason) => setActionError(errorMessage(reason)))
              }
            >
              <X size={11} />
            </IconButton>
          </div>
        </header>

        <div className="relative flex min-h-0 flex-1 flex-col overflow-hidden px-3">
          {loading && !dashboard ? (
            <div className="flex flex-1 items-center justify-center gap-2 text-[10px] text-zinc-500">
              <Spinner size={12} /> Loading model intelligence…
            </div>
          ) : dashboard ? (
            <>
              <div className="flex items-end justify-between gap-3">
                <div>
                  <div className="text-[8px] font-medium uppercase tracking-[0.16em] text-violet-300/60">
                    Unlimited models
                  </div>
                  <div className="mt-0.5 flex items-center gap-1.5">
                    <InfinityIcon size={18} className="text-violet-300" />
                    <span className="text-2xl font-semibold leading-none tracking-tight text-zinc-50">
                      {dashboard.summary.unlimited_models}
                    </span>
                  </div>
                </div>
                <div className="flex items-center gap-1.5 pb-0.5">
                  <MiniStat
                    label="Free"
                    value={dashboard.summary.free_models}
                    icon={Sparkles}
                    tone="text-emerald-200"
                  />
                  <MiniStat
                    label="Models"
                    value={dashboard.summary.total_models}
                    icon={Layers}
                    tone="text-zinc-200"
                  />
                </div>
              </div>

              <div className="mt-2 flex items-center gap-1.5 text-[8px] text-zinc-500">
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    dashboard.freshness.stale
                      ? "bg-amber-400 shadow-[0_0_6px_rgba(251,191,36,0.7)]"
                      : "bg-emerald-400 shadow-[0_0_6px_rgba(52,211,153,0.7)]"
                  }`}
                />
                <span>{dashboard.freshness.stale ? "Cached data" : "Sources live"}</span>
                <span className="text-zinc-700">·</span>
                <span>
                  {healthySources}/{totalSources} sources
                </span>
                <span className="ml-auto text-zinc-600">
                  {dashboard.last_sync?.last_success_at
                    ? formatRelativeTime(dashboard.last_sync.last_success_at, now)
                    : "No sync yet"}
                </span>
              </div>

              <div className="mt-2 min-h-0 flex-1 overflow-y-auto rounded-xl border border-white/[0.06] bg-black/15 px-2.5 py-1.5">
                <div className="mb-1 flex items-center justify-between text-[7px] uppercase tracking-[0.16em] text-zinc-600">
                  <span>Explicit evidence</span>
                  <span>{unlimited.length}</span>
                </div>
                {unlimited.length === 0 ? (
                  <p className="mt-1.5 text-[9px] leading-4 text-zinc-600">
                    No model is explicitly confirmed unlimited.
                  </p>
                ) : (
                  <ul className="space-y-0">
                    {unlimited.map((model) => (
                      <li
                        key={model.id}
                        className="flex items-center gap-1.5 truncate text-[8px] leading-3 text-zinc-400"
                      >
                        <InfinityIcon size={8} className="shrink-0 text-violet-300/70" />
                        <span className="truncate">{model.name}</span>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </>
          ) : (
            <div className="flex flex-1 flex-col items-center justify-center gap-2 px-4 text-center">
              <p className="line-clamp-3 text-[9px] leading-4 text-rose-200/80">
                {error ?? "No model data is available yet."}
              </p>
              <button
                type="button"
                onClick={() => void sync()}
                className="rounded-md border border-white/[0.08] px-2 py-1 text-[9px] text-zinc-400 hover:bg-white/[0.04]"
              >
                Retry sync
              </button>
            </div>
          )}
          {actionError ? (
            <p className="truncate pt-1 text-[8px] text-rose-300/70" title={actionError}>
              {actionError}
            </p>
          ) : null}
        </div>

        <footer className="relative flex items-center justify-between px-3 pb-2.5 pt-1.5">
          <span className="text-[8px] text-zinc-600">
            {locked ? "Position locked" : "Drag to move"} · auto{" "}
            {dashboard?.settings.refreshIntervalMinutes ?? 30}m
          </span>
          <button
            type="button"
            onClick={() => void sync()}
            disabled={syncing}
            className="inline-flex items-center gap-1.5 rounded-md border border-violet-400/25 bg-violet-500/10 px-2 py-1 text-[9px] font-medium text-violet-200 transition-colors hover:bg-violet-500/20 disabled:opacity-60"
          >
            <RefreshCw size={9} className={syncing ? "animate-spin" : ""} />
            {syncing ? `${progress?.percent ?? 0}%` : "Sync"}
          </button>
        </footer>

        {snapOpen ? (
          <div className="absolute right-2.5 top-11 z-30 w-32 rounded-xl border border-white/[0.1] bg-[#15111d]/95 p-1.5 shadow-2xl backdrop-blur-xl">
            <div className="px-1 pb-1 text-[7px] uppercase tracking-[0.16em] text-zinc-600">
              Snap & lock
            </div>
            <div className="grid grid-cols-2 gap-1">
              {regions.map((region) => (
                <button
                  key={region.key}
                  type="button"
                  title={region.label}
                  onClick={() => snap(region.key)}
                  className="rounded-md border border-white/[0.06] px-1.5 py-1 text-[9px] text-zinc-400 transition-colors hover:border-violet-400/30 hover:bg-violet-400/10 hover:text-violet-200"
                >
                  {region.short}
                </button>
              ))}
            </div>
          </div>
        ) : null}
      </div>
    </div>
  );
}

function MiniStat({
  label,
  value,
  icon: Icon,
  tone,
}: {
  label: string;
  value: number;
  icon: React.ComponentType<{ size?: number; className?: string }>;
  tone: string;
}) {
  return (
    <div className="rounded-lg border border-white/[0.06] bg-white/[0.025] px-2 py-1">
      <div className="flex items-center gap-1 text-[7px] uppercase tracking-wider text-zinc-600">
        <Icon size={7} />
        {label}
      </div>
      <div className={`mt-0.5 text-[11px] font-semibold leading-none tabular-nums ${tone}`}>
        {value}
      </div>
    </div>
  );
}

function IconButton({
  label,
  active = false,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={onClick}
      className={`rounded-md p-1.5 transition-colors ${
        active
          ? "bg-violet-400/15 text-violet-200"
          : "text-zinc-500 hover:bg-white/[0.06] hover:text-zinc-200"
      }`}
    >
      {children}
    </button>
  );
}
