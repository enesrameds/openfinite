import { RefreshCw } from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { useManualSync } from "../hooks/useSync";

export function SyncButton({ compact = false }: { compact?: boolean }) {
  const syncing = useAppStore((state) => state.syncing);
  const progress = useAppStore((state) => state.progress);
  const sync = useManualSync();

  return (
    <button
      type="button"
      onClick={() => void sync()}
      disabled={syncing}
      title={progress?.message ?? "Synchronize all public sources"}
      className={`inline-flex items-center justify-center gap-2 rounded-lg border border-violet-400/30 bg-violet-500/15 font-medium text-violet-100 transition-colors hover:border-violet-300/40 hover:bg-violet-500/25 disabled:cursor-wait disabled:opacity-70 ${
        compact ? "h-8 px-2.5 text-[11px]" : "h-9 px-3.5 text-xs"
      }`}
    >
      <RefreshCw size={13} className={syncing ? "animate-spin" : ""} />
      {syncing
        ? progress
          ? `${progress.percent}%`
          : "Syncing…"
        : "Sync now"}
    </button>
  );
}
