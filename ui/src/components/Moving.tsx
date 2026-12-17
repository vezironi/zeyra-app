import { useState, type ReactNode } from "react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import { toCoreError, useI18n } from "../i18n";
import { ConfirmDialog } from "./ConfirmDialog";
import { OperationActions } from "./OperationActions";

type Request = { scanId: string; ids: string[]; title: string };

/** Onay, taşıma, sonuç ve geri alma. Dosya araçlarının üçü de bunu kullanır. */
export function useMoving(onChanged: () => void): { ask: (r: Request) => void; busy: boolean; view: ReactNode } {
  const { t, size } = useI18n();
  const [request, setRequest] = useState<Request | null>(null);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<CleanReport | null>(null);
  const [undoable, setUndoable] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function move({ scanId, ids }: Request) {
    setRequest(null);
    setBusy(true);
    setError(null);
    setReport(null);
    try {
      const r = await api.clean(scanId, ids);
      setReport(r);
      setUndoable(r.results.some((x) => x.outcome.status === "trashed"));
    } catch (e) {
      setError(t.error(toCoreError(e)));
    } finally {
      setBusy(false);
      onChanged();
    }
  }

  const left = report?.results.filter((r) => r.outcome.status !== "trashed") ?? [];
  const view = (
    <>
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">{t.files.moving}</p>}
      {report && (
        <section className="box moved" aria-label={t.files.lastResult}>
          <h2>{report.trashedBytes > 0 ? t.result.title(size(report.trashedBytes)) : t.result.nothing}</h2>
          {report.trashedBytes > 0 && <p>{t.result.text}</p>}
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
              onChanged();
            }}
          />
        </section>
      )}
      {request && (
        <ConfirmDialog
          title={request.title}
          text={t.cleanup.confirmText()}
          cancel={t.cancel}
          confirm={t.cleanup.move}
          onCancel={() => setRequest(null)}
          onConfirm={() => void move(request)}
        />
      )}
    </>
  );
  return { ask: setRequest, busy, view };
}
