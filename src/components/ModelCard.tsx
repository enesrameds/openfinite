import {
  ArrowUpRight,
  Boxes,
  Clock3,
  Cpu,
  Infinity as InfinityIcon,
  Star,
} from "lucide-react";
import type { ModelRecord } from "../types";
import {
  formatContext,
  formatPricePair,
  providerLabel,
} from "../services/format";
import {
  AvailabilityBadge,
  CampaignBadge,
  PricingBadge,
  UsageBadge,
} from "./StatusBadges";

export function ModelCard({
  model,
  onSelect,
  highlight = false,
}: {
  model: ModelRecord;
  onSelect: (id: string) => void;
  highlight?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={() => onSelect(model.id)}
      className={`group relative flex w-full flex-col overflow-hidden rounded-2xl border p-4 text-left transition-all ${
        highlight
          ? "border-violet-400/25 bg-violet-400/[0.045] hover:border-violet-300/40 hover:bg-violet-400/[0.07]"
          : "border-white/[0.07] bg-white/[0.025] hover:border-white/[0.14] hover:bg-white/[0.04]"
      }`}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <h3 className="truncate text-sm font-semibold text-zinc-100">
              {model.name}
            </h3>
            {model.featured ? (
              <Star size={12} className="shrink-0 fill-amber-300/20 text-amber-300" />
            ) : null}
          </div>
          <p className="mt-0.5 truncate text-[11px] text-zinc-500">
            {providerLabel(model.provider)}
            {model.upstream_provider ? ` · ${model.upstream_provider}` : ""}
          </p>
        </div>
        <div className="flex items-center gap-2">
          {model.usage.status === "unlimited" ? (
            <span className="flex h-7 w-7 items-center justify-center rounded-lg border border-violet-400/25 bg-violet-400/10 text-violet-200">
              <InfinityIcon size={15} />
            </span>
          ) : null}
          <ArrowUpRight
            size={14}
            className="text-zinc-600 transition-colors group-hover:text-zinc-300"
          />
        </div>
      </div>

      <div className="mt-3 flex flex-wrap gap-1.5">
        <PricingBadge status={model.pricing.status} />
        <UsageBadge status={model.usage.status} />
        <AvailabilityBadge status={model.availability.status} />
        <CampaignBadge status={model.campaign.status} />
      </div>

      {model.usage.caveat ? (
        <p className="mt-2 line-clamp-2 text-[10px] leading-4 text-sky-200/55">
          {model.usage.caveat}
        </p>
      ) : null}

      <div className="mt-4 grid grid-cols-2 gap-2 border-t border-white/[0.06] pt-3 text-[11px] text-zinc-500">
        <span className="flex items-center gap-1.5">
          <Cpu size={12} className="text-zinc-600" />
          {formatContext(model.context_limit)} context
        </span>
        <span className="flex items-center gap-1.5">
          <Boxes size={12} className="text-zinc-600" />
          {formatContext(model.output_limit)} output
        </span>
        <span className="col-span-2 truncate">
          {formatPricePair(
            model.pricing.input_per_million,
            model.pricing.output_per_million,
          )}
        </span>
        <span className="col-span-2 flex items-center gap-1.5 text-zinc-600">
          <Clock3 size={11} />
          Verified {new Date(model.verified_at).toLocaleString(undefined, {
            month: "short",
            day: "numeric",
            hour: "2-digit",
            minute: "2-digit",
          })}
        </span>
      </div>
    </button>
  );
}
