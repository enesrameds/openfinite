import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AppSettings,
  ChangeRecord,
  DashboardData,
  ModelDetail,
  SyncReport,
} from "../types";

export const api = {
  getDashboard: () => invoke<DashboardData>("get_dashboard"),
  getModelDetail: (modelId: string) =>
    invoke<ModelDetail | null>("get_model_detail", { modelId }),
  getChanges: (limit = 100) => invoke<ChangeRecord[]>("get_changes", { limit }),
  getSettings: () => invoke<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_settings", { settings }),
  syncNow: () => invoke<SyncReport>("sync_now"),
  getAppInfo: () => invoke<AppInfo>("get_app_info"),
  openSourceUrl: (url: string) => invoke<void>("open_source_url", { url }),
  showWidget: () => invoke<AppSettings>("show_widget"),
  hideWidget: () => invoke<AppSettings>("hide_widget"),
  showMainWindow: () => invoke<void>("show_main_window"),
  setWidgetLocked: (locked: boolean) =>
    invoke<AppSettings>("set_widget_locked", { locked }),
  snapWidget: (region: string) =>
    invoke<AppSettings>("snap_widget", { region }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object" && "message" in error) {
    return String((error as { message: unknown }).message);
  }
  return "An unexpected error occurred.";
}
