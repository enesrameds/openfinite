import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, errorMessage } from "../services/api";
import { useAppStore } from "../stores/appStore";
import type { SyncProgress, SyncReport } from "../types";

export function useAppBootstrap() {
  const setDashboard = useAppStore((state) => state.setDashboard);
  const setAppInfo = useAppStore((state) => state.setAppInfo);
  const setLoading = useAppStore((state) => state.setLoading);
  const setSyncing = useAppStore((state) => state.setSyncing);
  const setProgress = useAppStore((state) => state.setProgress);
  const setError = useAppStore((state) => state.setError);

  useEffect(() => {
    let disposed = false;
    let unlisten: Array<() => void> = [];

    const refresh = async () => {
      try {
        const dashboard = await api.getDashboard();
        if (!disposed) {
          setDashboard(dashboard);
          setError(null);
        }
      } catch (error) {
        if (!disposed) {
          setError(errorMessage(error));
          setLoading(false);
        }
      }
    };

    const bootstrap = async () => {
      setLoading(true);
      await refresh();
      try {
        const info = await api.getAppInfo();
        if (!disposed) setAppInfo(info);
      } catch {
        // App info is supplementary; the dashboard remains usable.
      }
      try {
        const listeners = await Promise.all([
          listen<SyncProgress>("sync://progress", (event) => {
            setSyncing(true);
            setProgress(event.payload);
          }),
          listen<SyncReport>("sync://completed", async () => {
            setSyncing(false);
            setProgress(null);
            await refresh();
          }),
          listen<{ message: string }>("sync://failed", async (event) => {
            setSyncing(false);
            setProgress(null);
            setError(event.payload.message);
            await refresh();
          }),
          listen("settings://updated", async () => {
            await refresh();
          }),
        ]);
        if (disposed) {
          listeners.forEach((off) => off());
        } else {
          unlisten = listeners;
        }
      } catch {
        // Event subscriptions require the Tauri host; initial data still loads.
      }
    };

    void bootstrap();
    return () => {
      disposed = true;
      unlisten.forEach((off) => off());
    };
  }, [setAppInfo, setDashboard, setError, setLoading, setProgress, setSyncing]);
}
