import { create } from "zustand";
import type {
  AppInfo,
  DashboardData,
  ModelDetail,
  PageKey,
  SyncProgress,
} from "../types";

interface AppStore {
  page: PageKey;
  dashboard: DashboardData | null;
  appInfo: AppInfo | null;
  loading: boolean;
  syncing: boolean;
  progress: SyncProgress | null;
  error: string | null;
  toast: string | null;
  selectedModelId: string | null;
  detail: ModelDetail | null;
  detailLoading: boolean;
  setPage: (page: PageKey) => void;
  setDashboard: (dashboard: DashboardData) => void;
  setAppInfo: (info: AppInfo) => void;
  setLoading: (loading: boolean) => void;
  setSyncing: (syncing: boolean) => void;
  setProgress: (progress: SyncProgress | null) => void;
  setError: (error: string | null) => void;
  setToast: (toast: string | null) => void;
  selectModel: (id: string | null) => void;
  setDetail: (detail: ModelDetail | null) => void;
  setDetailLoading: (loading: boolean) => void;
}

export const useAppStore = create<AppStore>((set) => ({
  page: "overview",
  dashboard: null,
  appInfo: null,
  loading: true,
  syncing: false,
  progress: null,
  error: null,
  toast: null,
  selectedModelId: null,
  detail: null,
  detailLoading: false,
  setPage: (page) => set({ page }),
  setDashboard: (dashboard) =>
    set({ dashboard, loading: false, syncing: dashboard.sync_in_progress }),
  setAppInfo: (appInfo) => set({ appInfo }),
  setLoading: (loading) => set({ loading }),
  setSyncing: (syncing) => set({ syncing }),
  setProgress: (progress) => set({ progress }),
  setError: (error) => set({ error }),
  setToast: (toast) => set({ toast }),
  selectModel: (selectedModelId) => set({ selectedModelId, detail: null }),
  setDetail: (detail) => set({ detail, detailLoading: false }),
  setDetailLoading: (detailLoading) => set({ detailLoading }),
}));
