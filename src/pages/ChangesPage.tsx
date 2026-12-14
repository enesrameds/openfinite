import { useCallback, useEffect, useState } from "react";
import {
  ArrowDownRight,
  ArrowUpRight,
  DollarSign,
  History,
  RefreshCw,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { api, errorMessage } from "../services/api";
import { useAppStore } from "../stores/appStore";
import type { ChangeRecord } from "../types";
import { ChangeTimeline } from "../components/ChangeTimeline";
import { Panel, PanelHeader } from "../components/ui/Panel";
import { Spinner } from "../components/ui/Spinner";

type ChangeFilter = "all" | "unlimited" | "pricing" | "availability" | "catalog";

const filterOptions: Array<{
  key: ChangeFilter;
  label: string;
  icon: React.ComponentType<{ size?: number }>;
}> = [
  { key: "all", label: "All changes", icon: History },
  { key: "unlimited", label: "Unlimited", icon: Sparkles },
  { key: "pricing", label: "Pricing", icon: DollarSign },
  { key: "availability", label: "Availability", icon: ShieldCheck },
  { key: "catalog", label: "Catalog", icon: ArrowUpRight },
];

function matchesFilter(change: ChangeRecord, filter: ChangeFilter): boolean {
  switch (filter) {
    case "unlimited":
      return change.kind === "unlimited_gained" || change.kind === "unlimited_lost";
    case "pricing":
      return change.kind === "pricing_changed";
    case "availability":
      return (
        change.kind === "region_changed" ||
        change.kind === "campaign_changed" ||
        change.kind === "availability_changed"
      );
    case "catalog":
      return change.kind === "model_added" || change.kind === "model_removed";
    case "all":
    default:
      return true;
  }
}

export function ChangesPage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const selectModel = useAppStore((state) => state.selectModel);
  const [changes, setChanges] = useState<ChangeRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState<ChangeFilter>("all");

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const result = await api.getChanges(300);
      setChanges(result);
      setError(null);
    } catch (reason) {
      setError(errorMessage(reason));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load, dashboard?.generated_at]);

  const filtered = changes.filter((change) => matchesFilter(change, filter));

  return (
    <div className="space-y-5">
      <Panel>
        <PanelHeader
          title="Change history"
          subtitle="Stored locally and compared field by field between complete snapshots"
          icon={History}
          action={
            <button
              type="button"
              onClick={() => void load()}
              disabled={loading}
              className="inline-flex items-center gap-1.5 rounded-lg border border-white/[0.08] px-2.5 py-1.5 text-[10px] text-zinc-400 hover:bg-white/[0.04] hover:text-zinc-200 disabled:opacity-50"
            >
              {loading ? <Spinner size={10} /> : <RefreshCw size={10} />}
              Reload
            </button>
          }
        />
        <div className="flex flex-wrap items-center gap-1.5 px-4 py-3">
          {filterOptions.map((option) => (
            <button
              key={option.key}
              type="button"
              onClick={() => setFilter(option.key)}
              className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-1 text-[10px] transition-colors ${
                filter === option.key
                  ? "border-violet-400/30 bg-violet-400/10 text-violet-200"
                  : "border-white/[0.07] text-zinc-500 hover:border-white/[0.14] hover:text-zinc-300"
              }`}
            >
              <option.icon size={10} />
              {option.label}
            </button>
          ))}
          <span className="ml-auto text-[10px] tabular-nums text-zinc-600">
            {filtered.length} events
          </span>
        </div>
      </Panel>

      <Panel>
        <div className="p-4">
          {loading && changes.length === 0 ? (
            <div className="space-y-3 py-4">
              {Array.from({ length: 5 }).map((_, index) => (
                <div
                  key={index}
                  className="h-12 animate-pulse rounded-lg bg-white/[0.025]"
                />
              ))}
            </div>
          ) : error ? (
            <div className="rounded-xl border border-rose-400/20 bg-rose-400/[0.05] p-4 text-xs text-rose-200">
              {error}
            </div>
          ) : (
            <ChangeTimeline
              changes={filtered}
              onSelect={selectModel}
              emptyTitle={
                changes.length === 0 ? "No changes detected yet" : "No changes in this category"
              }
              emptyDescription={
                changes.length === 0
                  ? "Changes are recorded after a second complete synchronization. The first snapshot establishes the baseline."
                  : "Try another category or wait for the next synchronization."
              }
            />
          )}
        </div>
      </Panel>

      <div className="flex items-start gap-2 rounded-xl border border-white/[0.05] bg-white/[0.015] px-4 py-3 text-[10px] leading-4 text-zinc-600">
        <ArrowDownRight size={12} className="mt-0.5 shrink-0" />
        Changes are derived from normalized model fields, not from a hardcoded list.
        Removed models are kept in history even when they disappear from the catalog.
      </div>
    </div>
  );
}
