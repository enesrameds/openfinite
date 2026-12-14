import { useEffect, useState } from "react";
import {
  ArrowRight,
  Clock3,
  Database,
  DollarSign,
  ExternalLink,
  Globe2,
  History,
  Infinity as InfinityIcon,
  Layers,
  ShieldCheck,
  TimerReset,
  X,
} from "lucide-react";
import type { ReactNode } from "react";
import type { ModelDetail } from "../types";
import { api, errorMessage } from "../services/api";
import { useAppStore } from "../stores/appStore";
import {
  formatContext,
  formatDateTime,
  formatNumber,
  formatUsd,
  providerLabel,
  titleCase,
} from "../services/format";
import {
  AvailabilityBadge,
  CampaignBadge,
  PricingBadge,
  UsageBadge,
} from "./StatusBadges";
import { ChangeTimeline } from "./ChangeTimeline";
import { Spinner } from "./ui/Spinner";

export function ModelDetailDrawer() {
  const selectedId = useAppStore((state) => state.selectedModelId);
  const detail = useAppStore((state) => state.detail);
  const loading = useAppStore((state) => state.detailLoading);
  const selectModel = useAppStore((state) => state.selectModel);
  const setDetail = useAppStore((state) => state.setDetail);
  const setDetailLoading = useAppStore((state) => state.setDetailLoading);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!selectedId) return;
    let cancelled = false;
    setError(null);
    setDetailLoading(true);
    api
      .getModelDetail(selectedId)
      .then((result) => {
        if (!cancelled) setDetail(result);
      })
      .catch((reason) => {
        if (!cancelled) {
          setError(errorMessage(reason));
          setDetail(null);
        }
      })
      .finally(() => {
        if (!cancelled) setDetailLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [selectedId, setDetail, setDetailLoading]);

  useEffect(() => {
    if (!selectedId) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") selectModel(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectedId, selectModel]);

  if (!selectedId) return null;

  return (
    <div className="fixed inset-0 z-50 flex justify-end">
      <button
        type="button"
        aria-label="Close model details"
        onClick={() => selectModel(null)}
        className="absolute inset-0 bg-black/60 backdrop-blur-[2px]"
      />
      <aside className="relative flex h-full w-full max-w-[560px] animate-[slide-in_180ms_ease-out] flex-col border-l border-white/[0.08] bg-[#0d0b12] shadow-2xl" role="dialog" aria-modal="true" aria-label="Model details">
        <div className="flex items-start justify-between gap-4 border-b border-white/[0.07] px-6 py-5">
          <div className="min-w-0">
            <h2 className="truncate text-lg font-semibold text-zinc-100">
              {detail?.model.name ?? "Model details"}
            </h2>
            <p className="mt-0.5 truncate font-mono text-[11px] text-zinc-500">
              {selectedId}
            </p>
          </div>
          <button
            type="button"
            onClick={() => selectModel(null)}
            className="rounded-lg p-1.5 text-zinc-500 transition-colors hover:bg-white/[0.05] hover:text-zinc-200"
          >
            <X size={16} />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto px-6 py-5">
          {loading ? <DetailSkeleton /> : null}
          {error ? (
            <div className="rounded-xl border border-rose-400/20 bg-rose-400/[0.06] p-4 text-xs text-rose-200">
              {error}
            </div>
          ) : null}
          {detail ? <DetailContent detail={detail} /> : null}
        </div>
      </aside>
    </div>
  );
}

function DetailContent({ detail }: { detail: ModelDetail }) {
  const model = detail.model;
  return (
    <div className="space-y-5">
      <div>
        <div className="flex flex-wrap items-center gap-1.5">
          <PricingBadge status={model.pricing.status} />
          <UsageBadge status={model.usage.status} />
          <AvailabilityBadge status={model.availability.status} />
          <CampaignBadge status={model.campaign.status} />
        </div>
        <p className="mt-3 text-xs leading-5 text-zinc-400">
          {model.description ?? "No model description was published."}
        </p>
        <div className="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[11px] text-zinc-600">
          <span>{providerLabel(model.provider)}</span>
          {model.upstream_provider ? <span>Upstream: {model.upstream_provider}</span> : null}
          {model.canonical_id ? <span>{model.canonical_id}</span> : null}
        </div>
      </div>

      <DetailSection title="Pricing" icon={DollarSign}>
        <div className="grid grid-cols-2 gap-2">
          <MiniStat label="Input / 1M" value={formatUsd(model.pricing.input_per_million)} />
          <MiniStat label="Output / 1M" value={formatUsd(model.pricing.output_per_million)} />
          <MiniStat
            label="Cache read / 1M"
            value={formatUsd(model.pricing.cache_read_per_million)}
          />
          <MiniStat
            label="Cache write / 1M"
            value={formatUsd(model.pricing.cache_write_per_million)}
          />
        </div>
        <p className="mt-3 text-[11px] leading-4 text-zinc-500">{model.pricing.reason}</p>
        {model.pricing.has_multipliers ? (
          <p className="mt-2 rounded-lg border border-amber-400/15 bg-amber-400/[0.05] px-3 py-2 text-[11px] leading-4 text-amber-200/80">
            Conditional price multipliers apply. The values above are the base list
            prices.
          </p>
        ) : null}
      </DetailSection>

      <DetailSection title="Usage limits" icon={InfinityIcon}>
        <div className="grid grid-cols-3 gap-2">
          <MiniStat label="Go" value={formatUsd(model.usage.go_monthly_usd)} />
          <MiniStat label="Go Plus" value={formatUsd(model.usage.go_plus_monthly_usd)} />
          <MiniStat label="Go Teams" value={formatUsd(model.usage.go_teams_monthly_usd)} />
        </div>
        {model.usage.console_go_monthly_usd != null ||
        model.usage.console_go_plus_monthly_usd != null ? (
          <div className="mt-2 flex items-center gap-2 text-[11px] text-zinc-500">
            <Database size={11} />
            Console cross-check: Go {formatUsd(model.usage.console_go_monthly_usd)} · Go
            Plus {formatUsd(model.usage.console_go_plus_monthly_usd)}
          </div>
        ) : null}
        <p className="mt-3 text-[11px] leading-4 text-zinc-500">{model.usage.reason}</p>
        {model.usage.caveat ? (
          <p className="mt-2 rounded-lg border border-sky-400/15 bg-sky-400/[0.05] px-3 py-2 text-[11px] leading-4 text-sky-200/80">
            {model.usage.caveat}
          </p>
        ) : null}
        {model.usage.estimated_requests_5h.go != null ? (
          <p className="mt-2 text-[11px] text-zinc-600">
            Estimated requests / 5h: Go{" "}
            {formatNumber(model.usage.estimated_requests_5h.go)} · Go Plus{" "}
            {formatNumber(model.usage.estimated_requests_5h.go_plus)}
          </p>
        ) : null}
      </DetailSection>

      <DetailSection title="Availability" icon={Globe2}>
        <InfoRow
          label="Regional restriction"
          value={
            model.availability.limited_regions == null
              ? "Unknown"
              : model.availability.limited_regions
                ? "Limited regions"
                : "Not reported"
          }
        />
        <p className="mt-2 text-[11px] leading-4 text-zinc-500">
          {model.availability.reason}
        </p>
        {model.availability.notes.length > 0 ? (
          <ul className="mt-2 space-y-1">
            {model.availability.notes.map((note) => (
              <li key={note} className="flex gap-2 text-[11px] text-zinc-500">
                <ArrowRight size={10} className="mt-1 shrink-0" />
                {note}
              </li>
            ))}
          </ul>
        ) : null}
      </DetailSection>

      <DetailSection title="Campaign status" icon={TimerReset}>
        <p className="text-[11px] leading-4 text-zinc-500">{model.campaign.reason}</p>
        {model.campaign.evidence.length > 0 ? (
          <ul className="mt-2 space-y-1">
            {model.campaign.evidence.map((item) => (
              <li key={item} className="text-[11px] leading-4 text-zinc-500">
                {item}
              </li>
            ))}
          </ul>
        ) : null}
      </DetailSection>

      <DetailSection title="Model metadata" icon={Layers}>
        <div className="grid grid-cols-2 gap-x-4 gap-y-2">
          <InfoRow label="Context" value={formatContext(model.context_limit)} />
          <InfoRow label="Max output" value={formatContext(model.output_limit)} />
          <InfoRow label="Input cap" value={formatContext(model.input_limit)} />
          <InfoRow label="Type" value={model.model_type ?? "Unknown"} />
          <InfoRow label="Family" value={model.family ?? "Unknown"} />
          <InfoRow
            label="Open weights"
            value={model.open_weights == null ? "Unknown" : model.open_weights ? "Yes" : "No"}
          />
          <InfoRow label="Released" value={model.release_date ?? "Unknown"} />
          <InfoRow label="Updated" value={model.last_updated ?? "Unknown"} />
          <InfoRow label="Knowledge" value={model.knowledge ?? "Unknown"} />
          <InfoRow label="Recommended API" value={model.recommended_api ?? "Unknown"} />
          <InfoRow
            label="Trains on data"
            value={
              model.training_on_data == null
                ? "Unknown"
                : model.training_on_data
                  ? "Yes"
                  : "No"
            }
          />
          <InfoRow
            label="Zero data retention"
            value={
              model.zero_data_retention == null
                ? "Unknown"
                : model.zero_data_retention
                  ? "Yes"
                  : "No"
            }
          />
        </div>
        <div className="mt-3 border-t border-white/[0.05] pt-3">
          <p className="text-[10px] uppercase tracking-wider text-zinc-600">Capabilities</p>
          <div className="mt-1.5 flex flex-wrap gap-1.5">
            {model.capabilities.tools ? <Chip>Tools</Chip> : null}
            {model.capabilities.reasoning ? <Chip>Reasoning</Chip> : null}
            {model.capabilities.structured_output ? <Chip>Structured output</Chip> : null}
            {model.capabilities.reasoning_efforts.map((effort) => (
              <Chip key={effort}>{titleCase(effort)} effort</Chip>
            ))}
            {model.modalities.input.map((modality) => (
              <Chip key={`in-${modality}`}>{modality} in</Chip>
            ))}
          </div>
        </div>
      </DetailSection>

      <DetailSection title="Source verification" icon={ShieldCheck}>
        <div className="space-y-2">
          {model.sources.map((source, index) => (
            <div
              key={`${source.source}-${source.field}-${index}`}
              className="rounded-lg border border-white/[0.06] bg-white/[0.02] p-3"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[11px] font-medium text-zinc-300">
                  {titleCase(source.source)}
                </span>
                <button
                  type="button"
                  onClick={() =>
                    void api.openSourceUrl(source.url).catch(() => undefined)
                  }
                  className="inline-flex items-center gap-1 text-[10px] text-violet-300 hover:text-violet-200"
                >
                  Open source <ExternalLink size={9} />
                </button>
              </div>
              <p className="mt-1 text-[11px] leading-4 text-zinc-500">{source.detail}</p>
              <p className="mt-1 flex items-center gap-1 text-[10px] text-zinc-600">
                <Clock3 size={9} /> {formatDateTime(source.observed_at)} · {source.field}
              </p>
            </div>
          ))}
        </div>
      </DetailSection>

      <DetailSection title="Historical changes" icon={History}>
        <ChangeTimeline
          changes={detail.changes}
          emptyTitle="No recorded changes"
          emptyDescription="This model has not changed since OpenFinite started tracking it."
        />
      </DetailSection>
    </div>
  );
}

function DetailSection({
  title,
  icon: Icon,
  children,
}: {
  title: string;
  icon: React.ComponentType<{ size?: number; className?: string }>;
  children: ReactNode;
}) {
  return (
    <section className="rounded-xl border border-white/[0.06] bg-white/[0.02] p-4">
      <h3 className="mb-3 flex items-center gap-2 text-xs font-semibold text-zinc-200">
        <Icon size={13} className="text-violet-300" />
        {title}
      </h3>
      {children}
    </section>
  );
}

function MiniStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-white/[0.05] bg-black/20 px-2.5 py-2">
      <div className="text-[9px] uppercase tracking-wider text-zinc-600">{label}</div>
      <div className="mt-0.5 truncate text-xs font-medium text-zinc-300">{value}</div>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="min-w-0">
      <div className="text-[9px] uppercase tracking-wider text-zinc-600">{label}</div>
      <div className="truncate text-[11px] text-zinc-300" title={value}>
        {value}
      </div>
    </div>
  );
}

function Chip({ children }: { children: ReactNode }) {
  return (
    <span className="rounded-md border border-white/[0.07] bg-white/[0.025] px-1.5 py-0.5 text-[10px] text-zinc-500">
      {children}
    </span>
  );
}

function DetailSkeleton() {
  return (
    <div className="space-y-4">
      <div className="flex gap-2">
        {[0, 1, 2].map((i) => (
          <div key={i} className="h-5 w-20 animate-pulse rounded-md bg-white/[0.05]" />
        ))}
      </div>
      <div className="h-3 w-3/4 animate-pulse rounded bg-white/[0.05]" />
      <div className="h-3 w-1/2 animate-pulse rounded bg-white/[0.04]" />
      {[0, 1, 2].map((i) => (
        <div key={i} className="h-28 animate-pulse rounded-xl border border-white/[0.05] bg-white/[0.02]" />
      ))}
      <div className="flex items-center gap-2 text-[11px] text-zinc-600">
        <Spinner /> Loading model details…
      </div>
    </div>
  );
}
