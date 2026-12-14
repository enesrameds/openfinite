import {
  CircleMinus,
  CirclePlus,
  DollarSign,
  Globe2,
  Infinity as InfinityIcon,
  ShieldCheck,
  TimerReset,
  History,
} from "lucide-react";
import type { ChangeRecord } from "../types";
import { formatRelativeTime } from "../services/format";
import { useNow } from "../hooks/useNow";
import { changeLabel, changeTone } from "./StatusBadges";
import { EmptyState } from "./ui/EmptyState";

const icons = {
  model_added: CirclePlus,
  model_removed: CircleMinus,
  unlimited_gained: InfinityIcon,
  unlimited_lost: InfinityIcon,
  pricing_changed: DollarSign,
  campaign_changed: TimerReset,
  region_changed: Globe2,
  availability_changed: ShieldCheck,
} as const;

const toneClass = {
  violet: "border-violet-400/25 bg-violet-400/10 text-violet-200",
  red: "border-rose-400/25 bg-rose-400/10 text-rose-200",
  blue: "border-sky-400/25 bg-sky-400/10 text-sky-200",
  green: "border-emerald-400/25 bg-emerald-400/10 text-emerald-200",
  amber: "border-amber-400/25 bg-amber-400/10 text-amber-200",
  pink: "border-pink-400/25 bg-pink-400/10 text-pink-200",
  neutral: "border-white/10 bg-white/[0.04] text-zinc-400",
} as const;

export function ChangeTimeline({
  changes,
  onSelect,
  emptyTitle = "No changes detected yet",
  emptyDescription = "OpenFinite will record new models, unlimited-status changes, pricing changes and availability changes after the next synchronization.",
}: {
  changes: ChangeRecord[];
  onSelect?: (modelId: string) => void;
  emptyTitle?: string;
  emptyDescription?: string;
}) {
  const now = useNow();
  if (changes.length === 0) {
    return (
      <EmptyState
        compact
        icon={History}
        title={emptyTitle}
        description={emptyDescription}
      />
    );
  }
  return (
    <ol className="relative space-y-1">
      <div className="absolute bottom-4 left-[15px] top-4 w-px bg-white/[0.06]" />
      {changes.map((change) => {
        const Icon = icons[change.kind] ?? History;
        const tone = changeTone(change.kind);
        const content = (
          <>
            <span
              className={`relative z-10 mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border ${toneClass[tone]}`}
            >
              <Icon size={14} />
            </span>
            <span className="min-w-0 flex-1">
              <span className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                <span className="text-xs font-medium text-zinc-200">
                  {changeLabel(change.kind)}
                </span>
                <span className="truncate text-xs text-zinc-500">
                  {change.model_name}
                </span>
              </span>
              {change.old_value || change.new_value ? (
                <span className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[11px] text-zinc-600">
                  {change.old_value ? <span>{change.old_value}</span> : null}
                  {change.old_value && change.new_value ? <span>→</span> : null}
                  {change.new_value ? (
                    <span className="text-zinc-400">{change.new_value}</span>
                  ) : null}
                </span>
              ) : null}
              <span className="mt-0.5 block text-[10px] text-zinc-600">
                {formatRelativeTime(change.detected_at, now)}
              </span>
            </span>
          </>
        );
        return (
          <li key={change.id}>
            {onSelect ? (
              <button
                type="button"
                onClick={() => onSelect(change.model_id)}
                className="flex w-full items-start gap-3 rounded-xl px-1.5 py-2 text-left transition-colors hover:bg-white/[0.03]"
              >
                {content}
              </button>
            ) : (
              <div className="flex items-start gap-3 px-1.5 py-2">{content}</div>
            )}
          </li>
        );
      })}
    </ol>
  );
}
