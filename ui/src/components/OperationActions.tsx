import { useContext, useState } from "react";
import { api } from "../api";
import type { CollisionChoice } from "../bindings/CollisionChoice";
import type { RestoreOutcome } from "../bindings/RestoreOutcome";
import type { RestoreResult } from "../bindings/RestoreResult";
import { LangContext, toCoreError, useI18n } from "../i18n";
import { ConfirmDialog, Dialog } from "./ConfirmDialog";
import { ToastContext } from "./Toast";

/** Bir işlemi geri alma ve kalıcı silme. Sonuç ekranı ve Geçmiş paylaşır. */
export function OperationActions(props: { op: number; canUndo: boolean; onChanged: () => void }) {
  const { t, size } = useI18n();
  const [ask, setAsk] = useState<"purge" | "collision" | null>(null);
  const [busy, setBusy] = useState(false);
  const [notes, setNotes] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  const toast = useContext(ToastContext);
  const lang = useContext(LangContext);

  async function run(f: () => Promise<string[]>) {
    setAsk(null);
    setBusy(true);
    setError(null);
    try {
      setNotes(await f());
    } catch (e) {
      setError(t.error(toCoreError(e)));
    } finally {
      setBusy(false);
      // Aynı işlemin bildirimindeki Geri al artık yanlış olur.
      toast.dismiss(props.op);
      props.onChanged();
    }
  }

  /** İlk turun sonuçları; çakışanlar kopya olarak geri alınınca ikisi birlikte anlatılır. */
  const [first, setFirst] = useState<RestoreResult[]>([]);
  const restore = (choice: CollisionChoice) =>
    run(async () => {
      const got = await api.restore(props.op, choice, lang);
      const results = choice === "skip" ? got : [...first.filter((r) => r.outcome.kind !== "collision"), ...got];
      if (choice === "skip") setFirst(got);
      const count = (k: RestoreOutcome["kind"]) => results.filter((r) => r.outcome.kind === k).length;
      const details = (k: "failed" | "stranded" | "browserOpen") =>
        results.flatMap((r) => (r.outcome.kind === k && "detail" in r.outcome ? [r.outcome.detail] : []));
      if (choice === "skip" && count("collision") > 0) setAsk("collision");
      const line = (n: number, text: (n: number) => string) => (n > 0 ? [text(n)] : []);
      return [
        ...line(count("restored"), t.op.restored),
        ...line(count("restoredPartly"), t.op.restoredPartly),
        ...line(count("gone"), t.op.gone),
        ...line(count("failed"), (n) => t.op.failed(n, details("failed").join(" "))),
        ...details("stranded").map(t.op.stranded),
        ...[...new Set(details("browserOpen"))].map(t.op.browserOpen),
      ];
    });

  const purge = () =>
    run(async () => {
      const r = await api.purge(props.op);
      return [
        ...(r.freedBytes > 0 ? [t.op.purged(size(r.freedBytes))] : []),
        ...(r.failed > 0 ? [t.op.purgeFailed(r.failed)] : []),
        ...(r.missing > 0 ? [t.op.gone(r.missing)] : []),
      ];
    });

  return (
    <div className="actions">
      {props.canUndo && (
        <div className="buttons">
          <button className="primary" disabled={busy} onClick={() => restore("skip")}>
            {t.op.undo}
          </button>
          <button className="plain" disabled={busy} onClick={() => setAsk("purge")}>
            {t.op.purge}
          </button>
        </div>
      )}
      <div role="status">
        {notes.map((n) => (
          <p key={n}>{n}</p>
        ))}
      </div>
      {error && <p role="alert">{error}</p>}
      {ask === "purge" && (
        <ConfirmDialog
          title={t.op.purgeTitle}
          text={t.op.purgeText}
          cancel={t.cancel}
          confirm={t.op.purgeYes}
          danger
          onCancel={() => setAsk(null)}
          onConfirm={purge}
        />
      )}
      {ask === "collision" && (
        <Dialog title={t.op.collisionTitle} onCancel={() => setAsk(null)}>
          <p>{t.op.collisionText}</p>
          <ul className="paths">
            {first
              .filter((r) => r.outcome.kind === "collision")
              .map((r) => (
                <li key={r.record}>{r.displayPath}</li>
              ))}
          </ul>
          <div className="buttons end">
            <button className="plain" autoFocus onClick={() => setAsk(null)}>
              {t.op.skip}
            </button>
            <button className="primary" onClick={() => restore("restoreAsCopy")}>
              {t.op.asCopy}
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}

const UNDOABLE = ["trashed", "unlocated", "purgeFailed"];
/** Kayıtlardan en az biri hâlâ çöpte sayılıyor mu? */
export const canUndo = (records: { state: string }[]) => records.some((r) => UNDOABLE.includes(r.state));
