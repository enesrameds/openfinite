import {
  ArrowRight,
  CircleHelp,
  Clock3,
  Gift,
  History,
  Infinity as InfinityIcon,
  Layers,
  RefreshCw,
} from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { useNow } from "../hooks/useNow";
import { formatDateTime, formatRelativeTime } from "../services/format";
import { StatCard } from "../components/ui/StatCard";
import { Panel, PanelHeader } from "../components/ui/Panel";
import { EmptyState } from "../components/ui/EmptyState";
import { SourceHealthPanel } from "../components/SourceHealthPanel";
import { ChangeTimeline } from "../components/ChangeTimeline";
import { ModelCard } from "../components/ModelCard";
import { SyncButton } from "../components/SyncButton";

export function OverviewPage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const loading = useAppStore((state) => state.loading);
  const setPage = useAppStore((state) => state.setPage);
  const selectModel = useAppStore((state) => state.selectModel);
  const now = useNow();

  if (!dashboard) {
    return loading ? (
      <OverviewSkeleton />
    ) : (
      <EmptyState
        icon={RefreshCw}
        title="No model data yet"
        description="OpenFinite has not cached a source response. Start a synchronization to discover the current OpenCode Go catalog."
        action={<SyncButton />}
      />
    );
  }

  if (!dashboard.has_data) {
    return (
      <div className="space-y-5">
        <EmptyState
          icon={RefreshCw}
          title="Waiting for the first successful sync"
          description={
            dashboard.freshness.stale_reason ??
            "No valid model snapshot is cached yet. OpenFinite will fetch the public sources when the network is available."
          }
          action={<SyncButton />}
        />
        <SourceHealthPanel health={dashboard.source_health} />
      </div>
    );
  }

  const summary = dashboard.summary;
  const unlimited = dashboard.models.filter((model) => model.usage.status === "unlimited");
  const free = dashboard.models.filter((model) => model.pricing.status === "free");

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-6">
        <StatCard
          label="Discovered models"
          value={summary.total_models}
          hint="From the live Go catalog"
          icon={Layers}
          accent="neutral"
          onClick={() => setPage("models")}
        />
        <StatCard
          label="Unlimited"
          value={summary.unlimited_models}
          hint="Explicit source evidence only"
          icon={InfinityIcon}
          accent="violet"
          onClick={() => setPage("unlimited")}
        />
        <StatCard
          label="Free"
          value={summary.free_models}
          hint={`${summary.free_unlimited_models} unlimited · ${summary.free_limited_models} limited`}
          icon={Gift}
          accent="green"
          onClick={() => setPage("free")}
        />
        <StatCard
          label="Limited"
          value={summary.limited_models}
          hint="Allowance or request cap"
          icon={Clock3}
          accent="amber"
          onClick={() => setPage("models")}
        />
        <StatCard
          label="Unknown"
          value={summary.unknown_models}
          hint="Never assumed unlimited"
          icon={CircleHelp}
          accent="neutral"
          onClick={() => setPage("models")}
        />
        <StatCard
          label="Last sync"
          value={
            dashboard.last_sync?.last_success_at
              ? formatRelativeTime(dashboard.last_sync.last_success_at, now)
              : "Never"
          }
          hint={
            dashboard.last_sync?.last_success_at
              ? formatDateTime(dashboard.last_sync.last_success_at)
              : "No successful synchronization"
          }
          icon={Clock3}
          accent="blue"
        />
      </div>

      <div className="grid gap-5 xl:grid-cols-[0.95fr_1.05fr]">
        <SourceHealthPanel health={dashboard.source_health} />
        <Panel>
          <PanelHeader
            title="Recent changes"
            subtitle="Detected between the last two valid snapshots"
            icon={History}
            action={
              <button
                type="button"
                onClick={() => setPage("changes")}
                className="inline-flex items-center gap-1 text-[10px] text-violet-300 hover:text-violet-200"
              >
                View all <ArrowRight size={10} />
              </button>
            }
          />
          <div className="px-4 py-3">
            <ChangeTimeline changes={dashboard.recent_changes.slice(0, 5)} onSelect={selectModel} />
          </div>
        </Panel>
      </div>

      <Panel>
        <PanelHeader
          title="Unlimited spotlight"
          subtitle="Only models confirmed unlimited by explicit source data"
          icon={InfinityIcon}
          action={
            <button
              type="button"
              onClick={() => setPage("unlimited")}
              className="inline-flex items-center gap-1 text-[10px] text-violet-300 hover:text-violet-200"
            >
              View all <ArrowRight size={10} />
            </button>
          }
        />
        <div className="p-4">
          {unlimited.length === 0 ? (
            <EmptyState
              compact
              icon={InfinityIcon}
              title="No explicitly unlimited models"
              description="Free pricing alone is not proof of unlimited usage. OpenFinite will only list a model here when a source explicitly confirms it."
            />
          ) : (
            <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              {unlimited.slice(0, 3).map((model) => (
                <ModelCard
                  key={model.id}
                  model={model}
                  onSelect={selectModel}
                  highlight
                />
              ))}
            </div>
          )}
        </div>
      </Panel>

      <Panel>
        <PanelHeader
          title="Free models"
          subtitle="Free pricing is shown independently from usage limits"
          icon={Gift}
          action={
            <button
              type="button"
              onClick={() => setPage("free")}
              className="inline-flex items-center gap-1 text-[10px] text-violet-300 hover:text-violet-200"
            >
              View all <ArrowRight size={10} />
            </button>
          }
        />
        <div className="p-4">
          {free.length === 0 ? (
            <EmptyState
              compact
              icon={Gift}
              title="No free-priced models discovered"
              description="Pricing is read directly from the published catalog. Missing prices remain unknown."
            />
          ) : (
            <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              {free.slice(0, 3).map((model) => (
                <ModelCard key={model.id} model={model} onSelect={selectModel} />
              ))}
            </div>
          )}
        </div>
      </Panel>
    </div>
  );
}

function OverviewSkeleton() {
  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-6">
        {Array.from({ length: 6 }).map((_, index) => (
          <div
            key={index}
            className="h-[108px] animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]"
          />
        ))}
      </div>
      <div className="grid gap-5 xl:grid-cols-2">
        <div className="h-64 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
        <div className="h-64 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
      </div>
    </div>
  );
}
