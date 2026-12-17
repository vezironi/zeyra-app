import { useState } from "react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import type { ItemView } from "../bindings/ItemView";
import { useI18n } from "../i18n";
import { OperationActions, canUndo } from "./OperationActions";

export function ResultView(props: { report: CleanReport; items: ItemView[]; onRescan: () => void }) {
  const { t, size } = useI18n();
  const { report } = props;
  const of = (status: string) => report.results.filter((r) => r.outcome.status === status);
  const [undoable, setUndoable] = useState(of("trashed").length > 0);
  const label = (id: string, path: string) => props.items.find((i) => i.id === id)?.label ?? path;

  // Kalıcı silinen veya geri alınan işlemde düğmeler kalkar.
  const refresh = () =>
    api.listHistory().then(
      (ops) => setUndoable(canUndo(ops.find((o) => o.id === report.op)?.records ?? [])),
      () => {},
    );

  const list = (status: "skipped" | "failed", title: string) => (
    <section aria-label={title} className="reasons">
      <h2>{title}</h2>
      <ul>
        {of(status).map((r) => (
          <li key={r.itemId} title={r.displayPath}>
            {label(r.itemId, r.displayPath)}
            <span>{r.outcome.status !== "trashed" && t.reason(r.outcome.reason)}</span>
          </li>
        ))}
      </ul>
    </section>
  );

  return (
    <>
      <header>
        <div>
          <h1>{of("trashed").length > 0 ? t.result.title(size(report.trashedBytes)) : t.result.nothing}</h1>
          {of("trashed").length > 0 && <p>{t.result.text}</p>}
        </div>
        <button className="plain" onClick={props.onRescan}>
          {t.cleanup.rescan}
        </button>
      </header>
      <div className="page">
        <OperationActions op={report.op} canUndo={undoable} onChanged={refresh} />
        {report.unlocated > 0 && <p>{t.result.unlocated(report.unlocated)}</p>}
        {of("skipped").length > 0 && list("skipped", t.result.skipped(of("skipped").length))}
        {of("failed").length > 0 && list("failed", t.result.failed(of("failed").length))}
      </div>
    </>
  );
}
