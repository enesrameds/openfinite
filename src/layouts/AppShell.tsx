import { CircleAlert, X } from "lucide-react";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";
import { ModelDetailDrawer } from "../components/ModelDetailDrawer";
import { Toast } from "../components/Toast";
import { useAppStore } from "../stores/appStore";
import { OverviewPage } from "../pages/OverviewPage";
import { UnlimitedPage } from "../pages/UnlimitedPage";
import { FreePage } from "../pages/FreePage";
import { ModelsPage } from "../pages/ModelsPage";
import { ChangesPage } from "../pages/ChangesPage";
import { SettingsPage } from "../pages/SettingsPage";

function PageRouter() {
  const page = useAppStore((state) => state.page);
  switch (page) {
    case "unlimited":
      return <UnlimitedPage />;
    case "free":
      return <FreePage />;
    case "models":
      return <ModelsPage />;
    case "changes":
      return <ChangesPage />;
    case "settings":
      return <SettingsPage />;
    case "overview":
    default:
      return <OverviewPage />;
  }
}

export function AppShell() {
  const error = useAppStore((state) => state.error);
  const setError = useAppStore((state) => state.setError);
  const syncing = useAppStore((state) => state.syncing);
  const progress = useAppStore((state) => state.progress);

  return (
    <div className="relative flex h-screen overflow-hidden bg-[#0b0a0f] text-zinc-200">
      <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_78%_-10%,rgba(124,58,237,0.12),transparent_38%),radial-gradient(circle_at_20%_110%,rgba(168,85,247,0.06),transparent_35%)]" />
      <div className="relative z-10 flex h-full w-full">
        <Sidebar />
        <div className="flex min-w-0 flex-1 flex-col">
          <Topbar />
          {syncing ? (
            <div className="h-0.5 w-full bg-violet-400/10" role="progressbar" aria-label="Synchronization progress" aria-valuemin={0} aria-valuemax={100} aria-valuenow={progress?.percent ?? 8}>
              <div
                className="h-full bg-gradient-to-r from-violet-500 to-fuchsia-400 transition-[width] duration-500"
                style={{ width: `${progress?.percent ?? 8}%` }}
              />
            </div>
          ) : null}
          <main className="flex-1 overflow-y-auto px-7 py-6">
            <div className="mx-auto max-w-[1440px]">
              {error ? (
                <div className="mb-5 flex items-start gap-3 rounded-xl border border-rose-400/20 bg-rose-400/[0.05] px-4 py-3" role="alert">
                  <CircleAlert size={15} className="mt-0.5 shrink-0 text-rose-300" />
                  <p className="flex-1 text-xs leading-5 text-rose-100/80">{error}</p>
                  <button
                    type="button"
                    onClick={() => setError(null)}
                    className="rounded p-0.5 text-rose-300/60 hover:text-rose-200"
                  >
                    <X size={13} />
                  </button>
                </div>
              ) : null}
              <PageRouter />
            </div>
          </main>
        </div>
      </div>
      <ModelDetailDrawer />
      <Toast />
    </div>
  );
}
