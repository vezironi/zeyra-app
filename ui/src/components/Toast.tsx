import { createContext, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { X } from "lucide-react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import { toCoreError, useI18n } from "../i18n";

export type ToastApi = {
  /** Çöpe taşıma bitti; en az bir öğe taşındıysa geri al bildirimi çıkar. */
  moved(report: CleanReport, onUndone: (complete: boolean) => void): void;
  /** İşlem başka yerden geri alındı ya da kalıcı silindi; bildirimi o işlem içinse kapatır. */
  dismiss(op: number): void;
};

/** Sağlayıcı yoksa bildirim çıkmaz (tek başına ekran testleri). */
export const ToastContext = createContext<ToastApi>({ moved() {}, dismiss() {} });

const SHOW_MS = 8000;

type Shown = {
  /** Her bildirimde artar; eski bildirimin geç gelen sonucu yenisinin üstüne yazılmasın. */
  key: number;
  op: number;
  bytes: number;
  count: number;
  onUndone: (complete: boolean) => void;
  at: "moved" | "undoing" | "undone" | "partial" | "failed";
  error?: string;
};

/** Uygulama düzeyinde tek bildirim alanı. `view` sayfanın en altına konur. */
export function useToastHost(onHistory: () => void) {
  const [shown, setShown] = useState<Shown | null>(null);
  const keys = useRef(0);

  const moved = useCallback((report: CleanReport, onUndone: (complete: boolean) => void) => {
    const count = report.results.filter((r) => r.outcome.status === "trashed").length;
    if (count === 0) return;
    setShown({ key: ++keys.current, op: report.op, bytes: report.trashedBytes, count, onUndone, at: "moved" });
  }, []);

  const dismiss = useCallback((op: number) => setShown((s) => (s?.op === op && s.at !== "undoing" ? null : s)), []);
  const toast = useMemo<ToastApi>(() => ({ moved, dismiss }), [moved, dismiss]);
  // Canlı bölge hep sayfada durur; ekran okuyucular yeni eklenen bölgeyi her zaman duyurmaz.
  const view = (
    <div className="toast-slot" role="status">
      {shown && <ToastView key={shown.key} shown={shown} set={setShown} onHistory={onHistory} />}
    </div>
  );
  return { toast, view };
}

function ToastView(props: {
  shown: Shown;
  set: (f: (s: Shown | null) => Shown | null) => void;
  onHistory: () => void;
}) {
  const { t, size } = useI18n();
  const { shown, set } = props;
  // Fare üstündeyken ya da odak içindeyken süre durur. Durum değişince (ör. Geri al düğmesi kalktı)
  // odak gitmiş olabilir ve blur gelmez; yalnızca odak bilgisi sıfırlanır, fare hâlâ üstündeyse süre durur.
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  useEffect(() => setFocused(false), [shown.at]);
  const held = hovered || focused;
  const close = useCallback(() => set((s) => (s?.key === shown.key ? null : s)), [set, shown.key]);
  const update = (patch: Partial<Shown>) => set((s) => (s?.key === shown.key ? { ...s, ...patch } : s));

  // Fare üstündeyken ya da odak içindeyken süre durur; her durum değişiminde baştan başlar.
  useEffect(() => {
    if (held || shown.at === "undoing") return;
    const id = setTimeout(close, SHOW_MS);
    return () => clearTimeout(id);
  }, [held, shown.at, close]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      // Esc önce açık pencereyi ya da yazılan kutuyu kapatır; geri alma şansı kaybolmasın.
      const typing = e.target instanceof HTMLElement && e.target.closest("input, textarea, select, [contenteditable]");
      if (typing || document.querySelector("dialog[open]")) return;
      close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  async function undo() {
    update({ at: "undoing" });
    let ok = false;
    try {
      const results = await api.restore(shown.op, "skip");
      ok = results.every((r) => r.outcome.kind === "restored" || r.outcome.kind === "restoredPartly");
      update({ at: ok ? "undone" : "partial" });
    } catch (e) {
      update({ at: "failed", error: t.error(toCoreError(e)) });
    } finally {
      shown.onUndone(ok);
    }
  }

  const title =
    shown.at === "undone"
      ? t.toast.undone
      : shown.at === "partial"
        ? t.toast.partial
        : shown.at === "failed"
          ? shown.error
          : t.toast.moved;
  return (
    <div
      className="toast"
      role="group"
      aria-label={t.toast.label}
      data-at={shown.at}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
    >
      <span>
        <b>{title}</b>
        {(shown.at === "moved" || shown.at === "undoing") && (
          <small>
            {size(shown.bytes)} · {t.cleanup.items(shown.count)}
          </small>
        )}
      </span>
      {(shown.at === "moved" || shown.at === "undoing") && (
        <button className="plain" aria-label={t.toast.undo} disabled={shown.at === "undoing"} onClick={() => void undo()}>
          {t.op.undo}
        </button>
      )}
      {shown.at === "partial" && (
        <button
          className="plain"
          onClick={() => {
            close();
            props.onHistory();
          }}
        >
          {t.toast.history}
        </button>
      )}
      <button className="icon" aria-label={t.window.close} onClick={close}>
        <X size={14} />
      </button>
    </div>
  );
}

