import { useCallback } from "react";
import { api, errorMessage } from "../services/api";
import { useAppStore } from "../stores/appStore";

export function useRefresh() {
  const setDashboard = useAppStore((state) => state.setDashboard);
  const setError = useAppStore((state) => state.setError);
  const setLoading = useAppStore((state) => state.setLoading);

  return useCallback(async () => {
    setLoading(true);
    try {
      const dashboard = await api.getDashboard();
      setDashboard(dashboard);
      setError(null);
      return dashboard;
    } catch (error) {
      setError(errorMessage(error));
      setLoading(false);
      return null;
    }
  }, [setDashboard, setError, setLoading]);
}

export function useManualSync() {
  const setSyncing = useAppStore((state) => state.setSyncing);
  const setError = useAppStore((state) => state.setError);
  const setToast = useAppStore((state) => state.setToast);
  const refresh = useRefresh();

  return useCallback(async () => {
    setSyncing(true);
    setError(null);
    try {
      const report = await api.syncNow();
      setToast(
        `Synchronized ${report.modelCount} models · ${report.changesDetected} changes detected`,
      );
      await refresh();
    } catch (error) {
      setError(errorMessage(error));
      await refresh();
    } finally {
      setSyncing(false);
    }
  }, [refresh, setError, setSyncing, setToast]);
}
