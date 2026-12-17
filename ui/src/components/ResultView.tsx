import type { CleanReport } from "../bindings/CleanReport";
import { useI18n } from "../i18n";
import type { CleanupState } from "../useCleanup";
import { OperationActions } from "./OperationActions";

export function ResultView({ report, c }: { report: CleanReport; c: CleanupState }) {
  const { t, size } = useI18n();
  const of = (status: string) => report.results.filter((r) => r.outcome.status === status);
  const label = (id: string, path: string) => c.items.find((i) => i.id === id)?.label ?? path;
  const moved = of("trashed").length > 0;

  const list = (status: "skipped" | "failed", title: string) => (
    <section aria-label={title}>
      <h2>{title}</h2>
      <ul className="box list">
        {of(status).map((r) => (
          <li key={r.itemId}>
            <span className="path">{label(r.itemId, r.displayPath)}</span>
            <span>{r.outcome.status !== "trashed" && t.reason(r.outcome.reason)}</span>
          </li>
        ))}
      </ul>
    </section>
  );

  return (
    <div className="page">
      <header className="head">
        <div>
          <h1>{moved ? t.result.title(size(report.trashedBytes)) : t.result.nothing}</h1>
          {moved && <p>{t.result.text}</p>}
        </div>
        <button className="plain" onClick={c.scan}>
          {t.cleanup.rescan}
        </button>
      </header>
      <OperationActions op={report.op} canUndo={c.undoable} onChanged={c.refreshUndo} />
      {report.unlocated > 0 && <p>{t.result.unlocated(report.unlocated)}</p>}
      {of("skipped").length > 0 && list("skipped", t.result.skipped(of("skipped").length))}
      {of("failed").length > 0 && list("failed", t.result.failed(of("failed").length))}
    </div>
  );
}
