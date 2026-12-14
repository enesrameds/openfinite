import {
  CircleHelp,
  Clock3,
  Gift,
  Infinity as InfinityIcon,
} from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { ModelCard } from "../components/ModelCard";
import { EmptyState } from "../components/ui/EmptyState";
import { Panel, PanelHeader } from "../components/ui/Panel";
import { SyncButton } from "../components/SyncButton";
import type { ModelRecord } from "../types";

export function FreePage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const loading = useAppStore((state) => state.loading);
  const selectModel = useAppStore((state) => state.selectModel);

  if (!dashboard) {
    return loading ? (
      <div className="h-72 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
    ) : (
      <EmptyState
        icon={Gift}
        title="No catalog loaded"
        description="Synchronize the public sources to discover free-priced models."
        action={<SyncButton />}
      />
    );
  }

  const free = dashboard.models.filter((model) => model.pricing.status === "free");
  const unlimited = free.filter((model) => model.usage.status === "unlimited");
  const limited = free.filter((model) => model.usage.status === "limited");
  const unknown = free.filter((model) => model.usage.status === "unknown");

  return (
    <div className="space-y-5">
      <Panel>
        <div className="flex flex-wrap items-center justify-between gap-4 px-6 py-5">
          <div>
            <div className="text-[10px] font-medium uppercase tracking-[0.16em] text-emerald-300/60">
              Free pricing
            </div>
            <h2 className="mt-1.5 text-2xl font-semibold tracking-tight text-zinc-100">
              {free.length} free {free.length === 1 ? "model" : "models"}
            </h2>
            <p className="mt-1.5 max-w-xl text-xs leading-5 text-zinc-500">
              Free means both input and output token prices are zero. It does not mean
              unlimited: usage is classified independently.
            </p>
          </div>
          <div className="flex items-center gap-4 text-center">
            <MiniCount label="Unlimited" value={unlimited.length} tone="text-violet-200" />
            <MiniCount label="Limited" value={limited.length} tone="text-amber-200" />
            <MiniCount label="Unknown" value={unknown.length} tone="text-zinc-300" />
          </div>
        </div>
      </Panel>

      <FreeGroup
        icon={InfinityIcon}
        title="Free · Unlimited"
        description="Zero token price and explicit unlimited evidence. Any published caveat is shown on the model."
        models={unlimited}
        onSelect={selectModel}
        tone="violet"
      />
      <FreeGroup
        icon={Clock3}
        title="Free · Limited"
        description="Zero token price, but a usage allowance or request cap applies."
        models={limited}
        onSelect={selectModel}
        tone="amber"
      />
      <FreeGroup
        icon={CircleHelp}
        title="Free · Limit unknown"
        description="Zero token price with no reliable usage-limit information. Not treated as unlimited."
        models={unknown}
        onSelect={selectModel}
        tone="neutral"
      />
    </div>
  );
}

function FreeGroup({
  icon,
  title,
  description,
  models,
  onSelect,
  tone,
}: {
  icon: React.ComponentType<{ size?: number; className?: string }>;
  title: string;
  description: string;
  models: ModelRecord[];
  onSelect: (id: string) => void;
  tone: "violet" | "amber" | "neutral";
}) {
  const border =
    tone === "violet"
      ? "border-violet-400/20"
      : tone === "amber"
        ? "border-amber-400/15"
        : "border-white/[0.07]";
  return (
    <Panel className={border}>
      <PanelHeader
        title={`${title} · ${models.length}`}
        subtitle={description}
        icon={icon}
      />
      <div className="p-4">
        {models.length === 0 ? (
          <p className="px-2 py-4 text-center text-[11px] text-zinc-600">
            No models in this group.
          </p>
        ) : (
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {models.map((model) => (
              <ModelCard
                key={model.id}
                model={model}
                onSelect={onSelect}
                highlight={tone === "violet"}
              />
            ))}
          </div>
        )}
      </div>
    </Panel>
  );
}

function MiniCount({
  label,
  value,
  tone,
}: {
  label: string;
  value: number;
  tone: string;
}) {
  return (
    <div className="min-w-16">
      <div className={`text-xl font-semibold tabular-nums ${tone}`}>{value}</div>
      <div className="text-[9px] uppercase tracking-wider text-zinc-600">{label}</div>
    </div>
  );
}
