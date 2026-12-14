import {
  CircleHelp,
  Clock3,
  DollarSign,
  Gift,
  Globe2,
  Infinity as InfinityIcon,
  ShieldCheck,
  Sparkles,
  TimerReset,
  TriangleAlert,
} from "lucide-react";
import type {
  AvailabilityStatus,
  CampaignStatus,
  PricingStatus,
  UsageStatus,
} from "../types";
import { Badge, type BadgeTone } from "./ui/Badge";

export function PricingBadge({ status }: { status: PricingStatus }) {
  if (status === "free") {
    return (
      <Badge tone="green" icon={Gift} title="Both input and output prices are zero">
        Free
      </Badge>
    );
  }
  if (status === "paid") {
    return (
      <Badge tone="blue" icon={DollarSign} title="Paid token pricing is published">
        Paid
      </Badge>
    );
  }
  return (
    <Badge tone="neutral" icon={CircleHelp} title="Pricing is missing or incomplete">
      Price unknown
    </Badge>
  );
}

export function UsageBadge({ status }: { status: UsageStatus }) {
  if (status === "unlimited") {
    return (
      <Badge tone="violet" icon={InfinityIcon} title="Explicitly confirmed unlimited by a source">
        Unlimited
      </Badge>
    );
  }
  if (status === "limited") {
    return (
      <Badge tone="amber" icon={Clock3} title="A usage allowance or request limit applies">
        Limited
      </Badge>
    );
  }
  return (
    <Badge tone="neutral" icon={CircleHelp} title="No reliable limit information">
      Limit unknown
    </Badge>
  );
}

export function AvailabilityBadge({ status }: { status: AvailabilityStatus }) {
  if (status === "available") {
    return (
      <Badge tone="green" icon={ShieldCheck} title="Available without a published restriction">
        Available
      </Badge>
    );
  }
  if (status === "region_restricted") {
    return (
      <Badge tone="blue" icon={Globe2} title="Regional restrictions are reported">
        Region restricted
      </Badge>
    );
  }
  if (status === "temporary") {
    return (
      <Badge tone="pink" icon={TimerReset} title="A limited-time campaign applies">
        Temporary
      </Badge>
    );
  }
  return (
    <Badge tone="neutral" icon={CircleHelp} title="Availability metadata is missing">
      Availability unknown
    </Badge>
  );
}

export function CampaignBadge({ status }: { status: CampaignStatus }) {
  if (status === "limited_time") {
    return (
      <Badge tone="amber" icon={TriangleAlert} title="A source explicitly marks this as limited time">
        Limited time
      </Badge>
    );
  }
  if (status === "permanent") {
    return (
      <Badge tone="green" icon={Sparkles} title="A source explicitly describes this as permanent">
        Permanent
      </Badge>
    );
  }
  return (
    <Badge tone="neutral" icon={CircleHelp} title="No campaign information is published">
      Campaign unknown
    </Badge>
  );
}

export function changeTone(kind: string): BadgeTone {
  switch (kind) {
    case "unlimited_gained":
      return "violet";
    case "unlimited_lost":
      return "red";
    case "pricing_changed":
      return "blue";
    case "model_added":
      return "green";
    case "model_removed":
      return "red";
    case "region_changed":
    case "availability_changed":
      return "amber";
    case "campaign_changed":
      return "pink";
    default:
      return "neutral";
  }
}

export function changeLabel(kind: string): string {
  return kind
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
