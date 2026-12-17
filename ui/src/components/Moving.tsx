import { useContext, useState, type ReactNode } from "react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import type { MoveWarning } from "../bindings/MoveWarning";
import { toCoreError, useI18n } from "../i18n";
import { ConfirmDialog } from "./ConfirmDialog";
import { canUndo, OperationActions } from "./OperationActions";
import { ToastContext } from "./Toast";

/** `note`: onay penceresinde ayrıca gösterilecek uyarı. */
type Request = { scanId: string; ids: string[]; title: string; path?: string; note?: string };

const movedCount = (r: CleanReport) => r.results.filter((x) => x.outcome.status === "trashed").length;

/** Onay, taşıma, sonuç ve geri alma. Dosya araçlarının üçü de bunu kullanır. */
export function useMoving(onChanged: () => void): { ask: (r: Request) => void; busy: boolean; view: ReactNode } {
  const { t, size } = useI18n();
  const toast = useContext(ToastContext);
  const [request, setRequest] = useState<(Request & { warnings: MoveWarning[] }) | null>(null);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<CleanReport | null>(null);
  const [undoable, setUndoable] = useState(false);
  const [undone, setUndone] = useState(false);
  const [moving, setMoving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function ask(r: Request) {
    setBusy(true);
    setError(null);
    try {
      setRequest({ ...r, warnings: await api.moveWarnings(r.scanId, r.ids) });
    } catch (e) {
      setError(t.error(toCoreError(e)));
    } finally {
      setBusy(false);
    }
  }

  async function move({ scanId, ids }: Request) {
    setRequest(null);
    setBusy(true);
    setMoving(true);
    setError(null);
    setReport(null);
    try {
      const r = await api.clean(scanId, ids);
      setReport(r);
      setUndoable(movedCount(r) > 0);
      setUndone(false);
      toast.moved(r, (complete) => {
        if (complete) {
          setUndoable(false);
          setUndone(true);
        } else {
          // Bir kısmı çöpte kaldı; sayfanın düğmeleri geçmişteki duruma göre kalır.
          api.listHistory().then(
            (ops) => setUndoable(canUndo(ops.find((o) => o.id === r.op)?.records ?? [])),
            () => {},
          );
        }
        onChanged();
      });
    } catch (e) {
      setError(t.error(toCoreError(e)));
    } finally {
      setBusy(false);
      setMoving(false);
      onChanged();
    }
  }

  const left = report?.results.filter((r) => r.outcome.status !== "trashed") ?? [];
  const view = (
    <>
      {error && <p role="alert">{error}</p>}
      {moving && <p role="status">{t.files.moving}</p>}
      {report && (
        <section className="box moved" aria-label={t.files.lastResult}>
          {!undone && (
            <>
              <h2>
                {report.trashedBytes > 0
                  ? t.result.title(size(report.trashedBytes))
                  : movedCount(report) > 0
                    ? t.files.movedItems(movedCount(report))
                    : t.result.nothing}
              </h2>
              {report.trashedBytes > 0 && <p>{t.result.text}</p>}
            </>
          )}
          {report.unlocated > 0 && <p>{t.result.unlocated(report.unlocated)}</p>}
          {left.map((r) => (
            <p key={r.itemId} className="notice">
              {r.displayPath}: {r.outcome.status !== "trashed" && t.reason(r.outcome.reason)}
            </p>
          ))}
          <OperationActions
            op={report.op}
            canUndo={undoable}
            onChanged={() => {
              setUndoable(false);
              setUndone(true);
              onChanged();
            }}
          />
        </section>
      )}
      {request && (
        <ConfirmDialog
          title={request.title}
          text={t.cleanup.confirmText()}
          path={request.path}
          warnings={[...(request.note ? [request.note] : []), ...request.warnings.map((w) => t.files.warning[w])]}
          cancel={t.cancel}
          confirm={t.cleanup.move}
          onCancel={() => setRequest(null)}
          onConfirm={() => void move(request)}
        />
      )}
    </>
  );
  return { ask: (r) => void ask(r), busy, view };
}
