import type { SourceKind } from "../types";

export const SOURCE_LABELS: Record<SourceKind, string> = {
  models_endpoint: "Models API",
  console_page: "Console limits",
  docs: "Go documentation",
};

export const SOURCE_URLS: Record<SourceKind, string> = {
  models_endpoint: "https://opencode.ai/inference/go/v1/models",
  console_page: "https://opencode.ai/console/go",
  docs: "https://opencode.ai/docs/console/go.md",
};

export function formatRelativeTime(
  timestamp: string | null | undefined,
  now = Date.now(),
): string {
  if (!timestamp) return "Never";
  const time = Date.parse(timestamp);
  if (Number.isNaN(time)) return "Unknown";
  const seconds = Math.max(0, Math.round((now - time) / 1000));
  if (seconds < 45) return "Just now";
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes}m ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.round(hours / 24);
  if (days < 30) return `${days}d ago`;
  return new Date(timestamp).toLocaleDateString(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
  });
}

export function formatAge(seconds: number | null | undefined): string {
  if (seconds == null) return "Unknown age";
  if (seconds < 60) return `${seconds}s`;
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes}m`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h`;
  return `${Math.floor(hours / 24)}d`;
}

export function formatDateTime(timestamp: string | null | undefined): string {
  if (!timestamp) return "Never";
  const date = new Date(timestamp);
  if (Number.isNaN(date.getTime())) return "Unknown";
  return date.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatNumber(value: number | null | undefined): string {
  if (value == null) return "Unknown";
  return new Intl.NumberFormat().format(value);
}

export function formatContext(tokens: number | null | undefined): string {
  if (tokens == null) return "Unknown";
  if (tokens >= 1_000_000) {
    const value = tokens / 1_000_000;
    return `${Number.isInteger(value) ? value : value.toFixed(1)}M`;
  }
  if (tokens >= 1_000) return `${Math.round(tokens / 1_000)}K`;
  return String(tokens);
}

export function formatUsd(value: number | null | undefined): string {
  if (value == null) return "Unknown";
  if (value === 0) return "$0";
  if (value < 0.01) return `$${value.toFixed(4)}`;
  if (value < 1) return `$${value.toFixed(3)}`;
  return `$${value.toFixed(value % 1 === 0 ? 0 : 2)}`;
}

export function formatPricePair(
  input: number | null,
  output: number | null,
): string {
  if (input == null && output == null) return "No price published";
  return `${formatUsd(input)} in · ${formatUsd(output)} out / 1M`;
}

export function titleCase(value: string): string {
  return value
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

export function providerLabel(provider: string): string {
  if (provider.toLowerCase() === "opencode") return "OpenCode Go";
  return provider;
}

export function uniqueValues(values: Array<string | null | undefined>): string[] {
  return [...new Set(values.filter((value): value is string => Boolean(value)))];
}
