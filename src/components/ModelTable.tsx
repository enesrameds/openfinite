import { ArrowUpRight, Star } from "lucide-react";
import type { ModelRecord } from "../types";
import { formatContext, formatDateTime, providerLabel } from "../services/format";
import {
  AvailabilityBadge,
  CampaignBadge,
  PricingBadge,
  UsageBadge,
} from "./StatusBadges";

export function ModelTable({
  models,
  onSelect,
}: {
  models: ModelRecord[];
  onSelect: (id: string) => void;
}) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full min-w-[820px] border-collapse text-left">
        <thead>
          <tr className="border-b border-white/[0.07] text-[11px] uppercase tracking-wider text-zinc-600">
            <th className="px-5 py-3 font-medium">Model</th>
            <th className="px-3 py-3 font-medium">Pricing</th>
            <th className="px-3 py-3 font-medium">Usage</th>
            <th className="px-3 py-3 font-medium">Availability</th>
            <th className="px-3 py-3 font-medium">Campaign</th>
            <th className="px-3 py-3 text-right font-medium">Context</th>
            <th className="px-5 py-3 text-right font-medium">Verified</th>
          </tr>
        </thead>
        <tbody>
          {models.map((model) => (
            <tr
              key={model.id}
              tabIndex={0}
              onClick={() => onSelect(model.id)}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  onSelect(model.id);
                }
              }}
              className="group cursor-pointer border-b border-white/[0.04] text-sm transition-colors last:border-0 hover:bg-white/[0.035] focus:bg-white/[0.035] focus:outline-none"
            >
              <td className="px-5 py-3">
                <div className="flex items-center gap-2">
                  <span className="font-medium text-zinc-200">{model.name}</span>
                  {model.featured ? (
                    <Star size={11} className="fill-amber-300/20 text-amber-300" />
                  ) : null}
                </div>
                <div className="mt-0.5 flex items-center gap-1.5 text-[11px] text-zinc-600">
                  <span className="truncate">{model.id}</span>
                  <span>·</span>
                  <span>{providerLabel(model.provider)}</span>
                </div>
              </td>
              <td className="px-3 py-3">
                <PricingBadge status={model.pricing.status} />
              </td>
              <td className="px-3 py-3">
                <UsageBadge status={model.usage.status} />
              </td>
              <td className="px-3 py-3">
                <AvailabilityBadge status={model.availability.status} />
              </td>
              <td className="px-3 py-3">
                <CampaignBadge status={model.campaign.status} />
              </td>
              <td className="px-3 py-3 text-right font-mono text-xs text-zinc-400">
                {formatContext(model.context_limit)}
              </td>
              <td className="px-5 py-3 text-right">
                <div className="flex items-center justify-end gap-2 text-[11px] text-zinc-600">
                  {formatDateTime(model.verified_at)}
                  <ArrowUpRight
                    size={12}
                    className="opacity-0 transition-opacity group-hover:opacity-100"
                  />
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
