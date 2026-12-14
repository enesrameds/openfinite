import { useMemo, useState } from "react";
import {
  CircleHelp,
  Clock3,
  Filter,
  Gift,
  Globe2,
  Infinity as InfinityIcon,
  Search,
  SlidersHorizontal,
  Table2,
  TimerReset,
  DollarSign,
  X,
} from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { ModelTable } from "../components/ModelTable";
import { EmptyState } from "../components/ui/EmptyState";
import { Panel } from "../components/ui/Panel";
import { SyncButton } from "../components/SyncButton";
import type { ModelRecord } from "../types";

type FilterKey =
  | "unlimited"
  | "free"
  | "paid"
  | "limited"
  | "region"
  | "temporary"
  | "unknown";

const filters: Array<{
  key: FilterKey;
  label: string;
  icon: React.ComponentType<{ size?: number }>;
}> = [
  { key: "unlimited", label: "Unlimited", icon: InfinityIcon },
  { key: "free", label: "Free", icon: Gift },
  { key: "paid", label: "Paid", icon: DollarSign },
  { key: "limited", label: "Limited", icon: Clock3 },
  { key: "region", label: "Region restricted", icon: Globe2 },
  { key: "temporary", label: "Temporary", icon: TimerReset },
  { key: "unknown", label: "Unknown status", icon: CircleHelp },
];

type SortKey = "name" | "context" | "price" | "verified" | "usage";

const sortLabels: Record<SortKey, string> = {
  name: "Name A–Z",
  context: "Largest context",
  price: "Lowest input price",
  verified: "Recently verified",
  usage: "Unlimited first",
};

function matchesFilter(model: ModelRecord, filter: FilterKey): boolean {
  switch (filter) {
    case "unlimited":
      return model.usage.status === "unlimited";
    case "free":
      return model.pricing.status === "free";
    case "paid":
      return model.pricing.status === "paid";
    case "limited":
      return model.usage.status === "limited";
    case "region":
      return (
        model.availability.status === "region_restricted" ||
        model.availability.limited_regions === true
      );
    case "temporary":
      return (
        model.campaign.status === "limited_time" ||
        model.availability.status === "temporary"
      );
    case "unknown":
      return (
        model.pricing.status === "unknown" ||
        model.usage.status === "unknown" ||
        model.availability.status === "unknown"
      );
  }
}

export function ModelsPage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const loading = useAppStore((state) => state.loading);
  const selectModel = useAppStore((state) => state.selectModel);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState<Set<FilterKey>>(new Set());
  const [sort, setSort] = useState<SortKey>("name");

  const filtered = useMemo(() => {
    if (!dashboard) return [];
    const normalized = query.trim().toLowerCase();
    const models = dashboard.models.filter((model) => {
      const matchesQuery =
        !normalized ||
        model.name.toLowerCase().includes(normalized) ||
        model.id.toLowerCase().includes(normalized) ||
        (model.family ?? "").toLowerCase().includes(normalized) ||
        (model.upstream_provider ?? "").toLowerCase().includes(normalized);
      const matchesFilters = [...active].every((filter) =>
        matchesFilter(model, filter),
      );
      return matchesQuery && matchesFilters;
    });

    return models.sort((left, right) => {
      switch (sort) {
        case "context":
          return (right.context_limit ?? -1) - (left.context_limit ?? -1);
        case "price": {
          const a = left.pricing.input_per_million ?? Number.POSITIVE_INFINITY;
          const b = right.pricing.input_per_million ?? Number.POSITIVE_INFINITY;
          return a - b;
        }
        case "verified":
          return Date.parse(right.verified_at) - Date.parse(left.verified_at);
        case "usage": {
          const rank = { unlimited: 0, limited: 1, unknown: 2 } as const;
          return rank[left.usage.status] - rank[right.usage.status];
        }
        case "name":
        default:
          return left.name.localeCompare(right.name);
      }
    });
  }, [active, dashboard, query, sort]);

  if (!dashboard) {
    return loading ? (
      <div className="h-72 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
    ) : (
      <EmptyState
        icon={Table2}
        title="No models discovered"
        description="Synchronize the public catalog to populate the model table."
        action={<SyncButton />}
      />
    );
  }

  const toggleFilter = (key: FilterKey) => {
    setActive((current) => {
      const next = new Set(current);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  return (
    <div className="space-y-4">
      <Panel>
        <div className="flex flex-wrap items-center gap-3 px-4 py-3">
          <div className="relative min-w-[220px] flex-1">
            <Search
              size={14}
              className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-zinc-600"
            />
            <input
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Search by model, ID, family or provider…"
              className="h-9 w-full rounded-lg border border-white/[0.07] bg-black/20 pl-9 pr-8 text-xs text-zinc-200 outline-none transition-colors placeholder:text-zinc-600 focus:border-violet-400/30"
            />
            {query ? (
              <button
                type="button"
                onClick={() => setQuery("")}
                className="absolute right-2.5 top-1/2 -translate-y-1/2 text-zinc-600 hover:text-zinc-300"
              >
                <X size={12} />
              </button>
            ) : null}
          </div>
          <div className="flex items-center gap-2">
            <SlidersHorizontal size={13} className="text-zinc-600" />
            <select
              value={sort}
              onChange={(event) => setSort(event.target.value as SortKey)}
              className="h-9 rounded-lg border border-white/[0.07] bg-[#121018] px-2.5 text-xs text-zinc-300 outline-none focus:border-violet-400/30"
            >
              {Object.entries(sortLabels).map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          </div>
          <span className="text-[11px] tabular-nums text-zinc-600">
            {filtered.length} / {dashboard.models.length}
          </span>
        </div>
        <div className="flex flex-wrap items-center gap-1.5 border-t border-white/[0.06] px-4 py-2.5">
          <Filter size={12} className="mr-1 text-zinc-600" />
          {filters.map((filter) => {
            const isActive = active.has(filter.key);
            return (
              <button
                key={filter.key}
                type="button"
                onClick={() => toggleFilter(filter.key)}
                className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-1 text-[10px] transition-colors ${
                  isActive
                    ? "border-violet-400/30 bg-violet-400/10 text-violet-200"
                    : "border-white/[0.07] bg-white/[0.02] text-zinc-500 hover:border-white/[0.14] hover:text-zinc-300"
                }`}
              >
                <filter.icon size={10} />
                {filter.label}
              </button>
            );
          })}
          {active.size > 0 ? (
            <button
              type="button"
              onClick={() => setActive(new Set())}
              className="ml-1 text-[10px] text-zinc-600 underline decoration-white/20 underline-offset-2 hover:text-zinc-300"
            >
              Clear
            </button>
          ) : null}
        </div>
      </Panel>

      <Panel className="overflow-hidden">
        {filtered.length === 0 ? (
          <div className="p-4">
            <EmptyState
              compact
              icon={Search}
              title="No models match"
              description="Adjust the search text or remove one of the active filters."
              action={
                <button
                  type="button"
                  onClick={() => {
                    setQuery("");
                    setActive(new Set());
                  }}
                  className="rounded-lg border border-white/[0.08] px-3 py-1.5 text-[11px] text-zinc-300 hover:bg-white/[0.04]"
                >
                  Reset filters
                </button>
              }
            />
          </div>
        ) : (
          <ModelTable models={filtered} onSelect={selectModel} />
        )}
      </Panel>
    </div>
  );
}
