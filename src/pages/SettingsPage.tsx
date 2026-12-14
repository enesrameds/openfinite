import { useEffect, useState } from "react";
import {
  Bell,
  Database,
  ExternalLink,
  HardDrive,
  Monitor,
  RefreshCw,
  Save,
  Settings2,
  ShieldCheck,
  Timer,
} from "lucide-react";
import type { ReactNode } from "react";
import type { AppSettings } from "../types";
import { api, errorMessage } from "../services/api";
import { useAppStore } from "../stores/appStore";
import { useRefresh } from "../hooks/useSync";
import { Panel, PanelHeader } from "../components/ui/Panel";
import { Toggle } from "../components/ui/Toggle";
import { SyncButton } from "../components/SyncButton";
import { Spinner } from "../components/ui/Spinner";

export function SettingsPage() {
  const dashboard = useAppStore((state) => state.dashboard);
  const appInfo = useAppStore((state) => state.appInfo);
  const setToast = useAppStore((state) => state.setToast);
  const refresh = useRefresh();
  const [form, setForm] = useState<AppSettings | null>(dashboard?.settings ?? null);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!form && dashboard) setForm(dashboard.settings);
  }, [dashboard, form]);

  if (!form) {
    return (
      <div className="h-64 animate-pulse rounded-2xl border border-white/[0.05] bg-white/[0.02]" />
    );
  }

  const update = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setForm((current) => (current ? { ...current, [key]: value } : current));
    setDirty(true);
    setError(null);
  };

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      const saved = await api.updateSettings(form);
      setForm(saved);
      setDirty(false);
      setToast("Settings saved.");
      await refresh();
    } catch (reason) {
      setError(errorMessage(reason));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-5 pb-4">
      {error ? (
        <div className="rounded-xl border border-rose-400/20 bg-rose-400/[0.05] px-4 py-3 text-xs text-rose-200">
          {error}
        </div>
      ) : null}

      <div className="grid gap-5 xl:grid-cols-2">
        <Panel>
          <PanelHeader
            title="Synchronization"
            subtitle="How often OpenFinite checks the public sources"
            icon={RefreshCw}
            action={<SyncButton compact />}
          />
          <div className="space-y-1 px-5 py-3">
            <SettingRow
              icon={Timer}
              label="Refresh interval"
              description="Background checks are throttled to this interval. Manual sync is always available."
              control={
                <div className="flex items-center gap-2">
                  <input
                    type="number"
                    min={1}
                    max={1440}
                    value={form.refreshIntervalMinutes}
                    onChange={(event) =>
                      update(
                        "refreshIntervalMinutes",
                        Math.max(1, Math.min(1440, Number(event.target.value) || 30)),
                      )
                    }
                    className="h-8 w-20 rounded-lg border border-white/[0.08] bg-black/20 px-2 text-right text-xs text-zinc-200 outline-none focus:border-violet-400/30"
                    aria-label="Refresh interval in minutes"
                  />
                  <span className="text-[10px] text-zinc-600">min</span>
                </div>
              }
            />
            <div className="rounded-lg border border-white/[0.05] bg-black/10 px-3 py-2.5 text-[10px] leading-4 text-zinc-600">
              Default is 30 minutes. OpenFinite syncs on startup only when cached
              data is older than the interval, and retries failed sources with
              backoff.
            </div>
          </div>
        </Panel>

        <Panel>
          <PanelHeader
            title="Notifications"
            subtitle="Native Windows notifications for selected changes"
            icon={Bell}
          />
          <div className="space-y-1 px-5 py-3">
            <SettingRow
              icon={Bell}
              label="Enable notifications"
              description="Notify after a sync detects important changes."
              control={
                <Toggle
                  label="Enable notifications"
                  checked={form.notificationsEnabled}
                  onChange={(value) => update("notificationsEnabled", value)}
                />
              }
            />
            <SettingRow
              label="New or removed models"
              description="Catalog membership changes."
              control={
                <Toggle
                  label="Notify for new models"
                  checked={form.notifyNewModels}
                  disabled={!form.notificationsEnabled}
                  onChange={(value) => update("notifyNewModels", value)}
                />
              }
            />
            <SettingRow
              label="Unlimited status"
              description="A model gained or lost unlimited evidence."
              control={
                <Toggle
                  label="Notify for unlimited changes"
                  checked={form.notifyUnlimitedChanges}
                  disabled={!form.notificationsEnabled}
                  onChange={(value) => update("notifyUnlimitedChanges", value)}
                />
              }
            />
            <SettingRow
              label="Pricing"
              description="Token prices changed."
              control={
                <Toggle
                  label="Notify for pricing changes"
                  checked={form.notifyPricingChanges}
                  disabled={!form.notificationsEnabled}
                  onChange={(value) => update("notifyPricingChanges", value)}
                />
              }
            />
            <SettingRow
              label="Availability and campaigns"
              description="Regional, availability or limited-time changes."
              control={
                <Toggle
                  label="Notify for availability changes"
                  checked={form.notifyAvailabilityChanges}
                  disabled={!form.notificationsEnabled}
                  onChange={(value) => update("notifyAvailabilityChanges", value)}
                />
              }
            />
          </div>
        </Panel>

        <Panel>
          <PanelHeader
            title="Desktop behavior"
            subtitle="Window, tray and startup preferences"
            icon={Monitor}
          />
          <div className="space-y-1 px-5 py-3">
            <SettingRow
              icon={Monitor}
              label="Close to tray"
              description="Keep synchronizing in the background when the window closes."
              control={
                <Toggle
                  label="Close to tray"
                  checked={form.closeToTray}
                  onChange={(value) => update("closeToTray", value)}
                />
              }
            />
            <SettingRow
              label="Minimize to tray"
              description="Hide the window when minimized."
              control={
                <Toggle
                  label="Minimize to tray"
                  checked={form.minimizeToTray}
                  onChange={(value) => update("minimizeToTray", value)}
                />
              }
            />
            <SettingRow
              icon={Monitor}
              label="Desktop widget"
              description="Pin a compact, semi-transparent monitor to the desktop. Snap it to a corner and lock it from the widget header; reopen it here or from the tray."
              control={
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    onClick={() =>
                      void api
                        .showWidget()
                        .then((saved) =>
                          setForm((current) =>
                            current
                              ? {
                                  ...current,
                                  widgetEnabled: saved.widgetEnabled,
                                  widgetLocked: saved.widgetLocked,
                                  widgetX: saved.widgetX,
                                  widgetY: saved.widgetY,
                                }
                              : current,
                          ),
                        )
                        .catch((reason) => setError(errorMessage(reason)))
                    }
                    className="rounded-md border border-white/[0.08] px-2 py-1 text-[10px] text-zinc-400 transition-colors hover:bg-white/[0.04] hover:text-zinc-200"
                  >
                    Show now
                  </button>
                  <Toggle
                    label="Desktop widget"
                    checked={form.widgetEnabled}
                    onChange={(value) => update("widgetEnabled", value)}
                  />
                </div>
              }
            />
            <SettingRow
              label="Launch at startup"
              description="Start OpenFinite when you sign in to Windows."
              control={
                <Toggle
                  label="Launch at startup"
                  checked={form.launchAtStartup}
                  onChange={(value) => update("launchAtStartup", value)}
                />
              }
            />
            <div className="rounded-lg border border-white/[0.05] bg-black/10 px-3 py-2.5 text-[10px] leading-4 text-zinc-600">
              Use the tray menu to quit completely. Closing the window only hides it
              when close-to-tray is enabled.
            </div>
          </div>
        </Panel>

        <Panel>
          <PanelHeader
            title="Local data and sources"
            subtitle="Everything is stored on this device"
            icon={Database}
          />
          <div className="space-y-3 px-5 py-4">
            <div className="grid grid-cols-2 gap-3">
              <InfoBox label="Application" value={`${appInfo?.name ?? "OpenFinite"} v${appInfo?.version ?? "0.1.0"}`} />
              <InfoBox label="Storage schema" value={`v${appInfo?.schemaVersion ?? "?"}`} />
            </div>
            <div className="rounded-lg border border-white/[0.06] bg-black/20 p-3">
              <div className="flex items-center gap-1.5 text-[9px] uppercase tracking-wider text-zinc-600">
                <HardDrive size={10} /> Local database
              </div>
              <div
                className="mt-1 break-all font-mono text-[10px] leading-4 text-zinc-400"
                title={appInfo?.storagePath}
              >
                {appInfo?.storagePath ?? "Resolving…"}
              </div>
            </div>
            <div className="space-y-1">
              {(appInfo?.sources ?? []).map((source) => (
                <button
                  key={source.key}
                  type="button"
                  onClick={() => void api.openSourceUrl(source.url).catch(() => undefined)}
                  className="flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left text-[11px] text-zinc-500 transition-colors hover:bg-white/[0.03] hover:text-zinc-300"
                >
                  <span>{source.label}</span>
                  <span className="flex min-w-0 items-center gap-1.5 text-[10px] text-zinc-600">
                    <span className="truncate">{source.url.replace("https://", "")}</span>
                    <ExternalLink size={10} className="shrink-0" />
                  </span>
                </button>
              ))}
            </div>
            <div className="flex items-start gap-2 rounded-lg border border-emerald-400/10 bg-emerald-400/[0.03] px-3 py-2.5 text-[10px] leading-4 text-emerald-200/60">
              <ShieldCheck size={12} className="mt-0.5 shrink-0" />
              OpenFinite reads only public pages. It does not store account
              passwords, API keys or session tokens.
            </div>
          </div>
        </Panel>
      </div>

      <div className="flex items-center justify-between rounded-xl border border-white/[0.07] bg-white/[0.025] px-4 py-3">
        <div className="flex items-center gap-2 text-[11px] text-zinc-500">
          <Settings2 size={13} className="text-zinc-600" />
          {dirty ? "You have unsaved settings." : "All settings are saved."}
        </div>
        <button
          type="button"
          onClick={() => void save()}
          disabled={!dirty || saving}
          className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-violet-500/80 px-3 text-[11px] font-medium text-white transition-colors hover:bg-violet-500 disabled:cursor-not-allowed disabled:opacity-40"
        >
          {saving ? <Spinner size={11} /> : <Save size={12} />}
          Save settings
        </button>
      </div>
    </div>
  );
}

function SettingRow({
  label,
  description,
  control,
  icon: Icon,
}: {
  label: string;
  description: string;
  control: ReactNode;
  icon?: React.ComponentType<{ size?: number; className?: string }>;
}) {
  return (
    <div className="flex items-start justify-between gap-4 border-b border-white/[0.04] py-3 last:border-0">
      <div className="min-w-0">
        <div className="flex items-center gap-1.5 text-xs font-medium text-zinc-300">
          {Icon ? <Icon size={12} className="text-zinc-600" /> : null}
          {label}
        </div>
        <p className="mt-0.5 text-[10px] leading-4 text-zinc-600">{description}</p>
      </div>
      <div className="shrink-0 pt-0.5">{control}</div>
    </div>
  );
}

function InfoBox({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-white/[0.05] bg-black/20 px-3 py-2">
      <div className="text-[9px] uppercase tracking-wider text-zinc-600">{label}</div>
      <div className="mt-0.5 truncate text-[11px] text-zinc-300">{value}</div>
    </div>
  );
}
