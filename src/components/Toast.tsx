import { useEffect } from "react";
import { CircleCheck, X } from "lucide-react";
import { useAppStore } from "../stores/appStore";

export function Toast() {
  const toast = useAppStore((state) => state.toast);
  const setToast = useAppStore((state) => state.setToast);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 5000);
    return () => window.clearTimeout(timer);
  }, [toast, setToast]);

  if (!toast) return null;
  return (
    <div className="fixed bottom-5 right-5 z-[60] flex max-w-md items-start gap-3 rounded-xl border border-emerald-400/20 bg-[#101611] px-4 py-3 shadow-2xl" role="status" aria-live="polite">
      <CircleCheck size={15} className="mt-0.5 shrink-0 text-emerald-300" />
      <p className="flex-1 text-xs leading-5 text-zinc-300">{toast}</p>
      <button
        type="button"
        onClick={() => setToast(null)}
        className="rounded p-0.5 text-zinc-600 hover:text-zinc-300"
      >
        <X size={12} />
      </button>
    </div>
  );
}
