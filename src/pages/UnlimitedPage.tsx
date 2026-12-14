import { Infinity as InfinityIcon, ShieldCheck } from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { ModelCard } from "../components/ModelCard";
import { EmptyState } from "../components/ui/EmptyState";
import { Panel } from "../components/ui/Panel";
import { SyncButton } from "../components/SyncButton";

export function UnlimitedPage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const loading = useAppStore((state) => state.loading);
  const selectModel = useAppStore((state) => state.selectModel);

  if (!dashboard) {
    return loading ? (
      <div className="h-72 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
    ) : (
      <EmptyState
        icon={InfinityIcon}
        title="No catalog loaded"
        description="Synchronize the public sources to discover which models are explicitly confirmed as unlimited."
        action={<SyncButton />}
      />
    );
  }

  const unlimited = dashboard.models.filter((model) => model.usage.status === "unlimited");

  return (
    <div className="space-y-5">
      <Panel className="overflow-hidden">
        <div className="relative px-6 py-6">
          <div className="pointer-events-none absolute -right-20 -top-24 h-64 w-64 rounded-full bg-violet-500/[0.08] blur-3xl" />
          <div className="flex flex-wrap items-start justify-between gap-5">
            <div className="max-w-2xl">
              <div className="flex items-center gap-2 text-[10px] font-medium uppercase tracking-[0.16em] text-violet-300/70">
                <ShieldCheck size={12} /> Evidence first
              </div>
              <h2 className="mt-2 text-2xl font-semibold tracking-tight text-zinc-100">
                {unlimited.length} explicitly unlimited
                {unlimited.length === 1 ? " model" : " models"}
              </h2>
              <p className="mt-2 text-xs leading-5 text-zinc-500">
                A model appears here only when a source explicitly confirms unlimited
                usage. Free pricing, a missing limit, or a zero price never qualifies.
                When sources conflict, the result stays unknown.
              </p>
            </div>
            <SyncButton />
          </div>
          <div className="mt-5 flex flex-wrap gap-4 border-t border-white/[0.06] pt-4 text-[11px] text-zinc-500">
            <span>
              <span className="font-medium text-zinc-300">{unlimited.length}</span> unlimited
            </span>
            <span>
              <span className="font-medium text-zinc-300">
                {unlimited.filter((model) => model.pricing.status === "free").length}
              </span>{" "}
              also free
            </span>
            <span>
              <span className="font-medium text-zinc-300">
                {unlimited.filter((model) => model.availability.status === "region_restricted").length}
              </span>{" "}
              region restricted
            </span>
            <span>
              <span className="font-medium text-zinc-300">
                {unlimited.filter((model) => model.campaign.status === "limited_time").length}
              </span>{" "}
              limited-time campaigns
            </span>
          </div>
        </div>
      </Panel>

      {unlimited.length === 0 ? (
        <EmptyState
          icon={InfinityIcon}
          title="No explicit unlimited evidence"
          description="The current sources do not confirm unlimited usage for any model. OpenFinite deliberately leaves missing information unknown rather than assuming a free model is unlimited."
        />
      ) : (
        <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
          {unlimited.map((model) => (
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
  );
}
