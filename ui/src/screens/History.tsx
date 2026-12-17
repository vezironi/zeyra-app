import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import { SkeletonRows } from "../components/Skeleton";
import type { Reason } from "../bindings/Reason";
import type { OperationView } from "../bindings/OperationView";
import type { RecordState } from "../bindings/RecordState";
import { OperationActions, canUndo } from "../components/OperationActions";
import { toCoreError, useI18n } from "../i18n";

const NOT_MOVED: RecordState[] = ["pending", "skipped", "failed"];

/** Çöpe gerçekten giden (veya kalıcı silinen) kayıtlar. */
export const movedRecords = (op: OperationView) => op.records.filter((r) => !NOT_MOVED.includes(r.state));

export function History() {
  const { t, size, date } = useI18n();
  const [ops, setOps] = useState<OperationView[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = useCallback(() => {
    api.listHistory().then(setOps, (e) => setError(t.error(toCoreError(e))));
  }, [t]);
  useEffect(load, [load]);

  /** Kayıttaki neden: çekirdeğin yazdığı `Reason` JSON'u; okunamazsa olduğu gibi. */
  const why = (text: string | null): string | null => {
    if (!text) return null;
    try {
      return t.reason(JSON.parse(text) as Reason);
    } catch {
      return text;
    }
  };

  return (
    <div className="page">
      <header className="head">
        <div>
        <h1>{t.nav.history}</h1>
        <p>{t.history.emptyText}</p>
        </div>
      </header>
        {error && <p role="alert">{error}</p>}
        {!ops && !error && <SkeletonRows className="box flat" label={t.history.loading} rows={4} icon={0} />}
        {ops?.length === 0 && (
          <>
            <h2>{t.history.empty}</h2>
          </>
        )}
        <div className="stack" hidden={!ops?.length}>
        {ops?.map((op) => {
          const moved = movedRecords(op);
          const states = [...new Set((moved.length > 0 ? moved : op.records).map((r) => r.state))];
          return (
            <article key={op.id} className="box">
              <h2>{date(op.startedAt)}</h2>
              <p>
                <span>
                  {moved.length > 0
                    ? t.history.moved(moved.length, size(moved.reduce((s, r) => s + r.bytes, 0)))
                    : t.result.nothing}
                </span>
                {states.map((s) => (
                  <b key={s} className="tag">
                    {t.history.state[s]}
                  </b>
                ))}
              </p>
              <OperationActions op={op.id} canUndo={canUndo(op.records)} onChanged={load} />
              <details>
                <summary>{t.history.details}</summary>
                <ul>
                  {op.records.map((r) => (
                    <li key={r.id}>
                      <span className="path">{r.displayPath}</span>
                      <span>
                        {`${t.history.state[r.state]}, ${size(r.bytes)}`}
                        {why(r.reason) && ` · ${why(r.reason)}`}
                      </span>
                    </li>
                  ))}
                </ul>
              </details>
            </article>
          );
        })}
        </div>
    </div>
  );
}
