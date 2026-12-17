import { useEffect, useMemo, useRef, useState } from "react";
import { api } from "../api";
import type { Category } from "../bindings/Category";
import type { CleanReport } from "../bindings/CleanReport";
import type { ItemView } from "../bindings/ItemView";
import { CategoryGroup, groupItems, selectable } from "../components/CategoryGroup";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { Core } from "../components/Core";
import { ResultView } from "../components/ResultView";
import { toCoreError, useI18n } from "../i18n";

type Phase =
  | { at: "idle" | "scanning" }
  | { at: "ready"; scanId: string }
  | { at: "moving"; scanId: string; done: number; total: number }
  | { at: "deletingPackages"; scanId: string }
  | { at: "done"; report: CleanReport };

const total = (items: ItemView[]) => items.reduce((sum, i) => sum + i.bytes, 0);

export function Cleanup({ hasScanFolders }: { hasScanFolders: boolean }) {
  const { t, size } = useI18n();
  const [phase, setPhase] = useState<Phase>({ at: "idle" });
  const [items, setItems] = useState<ItemView[]>([]);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [unreadable, setUnreadable] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [ask, setAsk] = useState<{ what: "move" } | { what: "packages"; item: ItemView } | null>(null);
  const [hover, setHover] = useState<Category | null>(null);
  const text = useRef(t);
  text.current = t;

  useEffect(() => {
    const subs = [
      api.onScanEvent((e) => {
        if (e.kind === "item") {
          const item = e.detail;
          setItems((old) => [...old, item]);
          if (item.safety === "safe" && selectable(item)) setSelected((old) => new Set(old).add(item.id));
        } else if (e.kind === "unreadable") {
          setUnreadable(true);
        }
      }),
      api.onScanDone((d) => {
        if ("scanId" in d) {
          setPhase({ at: "ready", scanId: d.scanId });
        } else {
          setPhase({ at: "idle" });
          if (d.error.kind !== "cancelled") setError(text.current.error(d.error));
        }
      }),
      api.onCleanProgress((p) => setPhase((old) => (old.at === "moving" ? { ...old, ...p } : old))),
    ];
    return () => subs.forEach((s) => void s.then((off) => off()));
  }, []);

  const groups = useMemo(() => groupItems(items), [items]);
  const chosen = items.filter((i) => selected.has(i.id));
  const scanId = phase.at === "ready" ? phase.scanId : null;

  async function scan() {
    setPhase({ at: "scanning" });
    setItems([]);
    setSelected(new Set());
    setUnreadable(false);
    setError(null);
    setNote(null);
    try {
      await api.startScan();
    } catch (e) {
      setPhase({ at: "idle" });
      setError(t.error(toCoreError(e)));
    }
  }

  async function move() {
    if (!scanId) return;
    setAsk(null);
    setError(null);
    setPhase({ at: "moving", scanId, done: 0, total: chosen.length });
    try {
      setPhase({ at: "done", report: await api.clean(scanId, chosen.map((i) => i.id)) });
    } catch (e) {
      setPhase({ at: "ready", scanId });
      setError(t.error(toCoreError(e)));
    }
  }

  async function deletePackages(item: ItemView) {
    if (!scanId) return;
    setAsk(null);
    setError(null);
    setPhase({ at: "deletingPackages", scanId });
    try {
      setNote(t.cleanup.packagesDone(size(await api.cleanSystemPackages(scanId, item.id))));
    } catch (e) {
      setError(t.error(toCoreError(e)));
    }
    // Çekirdek bu öğeyi bir kez kullandırır; yeniden denemek için tarama gerekir.
    setItems((old) => old.filter((i) => i.id !== item.id));
    setPhase({ at: "ready", scanId });
  }

  function select(ids: string[], on: boolean) {
    setSelected((old) => {
      const next = new Set(old);
      for (const id of ids) on ? next.add(id) : next.delete(id);
      return next;
    });
  }

  if (phase.at === "done") return <ResultView report={phase.report} items={items} onRescan={scan} />;

  const alert = error && <p role="alert">{error}</p>;
  const empty = phase.at === "ready" && items.length === 0;

  if (phase.at === "idle" || empty) {
    return (
      <div className="start">
        <h1>{empty ? t.cleanup.nothing : t.cleanup.idleTitle}</h1>
        <p>{empty ? t.cleanup.nothingText : t.cleanup.idleText}</p>
        {!hasScanFolders && <p>{t.cleanup.foldersHint}</p>}
        {note && <p role="status">{note}</p>}
        {alert}
        <button className="primary" onClick={scan}>
          {empty ? t.cleanup.rescan : t.cleanup.scan}
        </button>
      </div>
    );
  }

  const scanning = phase.at === "scanning";
  const safe = total(items.filter((i) => i.safety === "safe"));
  return (
    <>
      <header>
        <div>
          <h1>{scanning ? t.cleanup.scanning : t.cleanup.total(size(total(items)))}</h1>
          <p role="status">{scanning ? t.cleanup.found(size(total(items))) : t.cleanup.safeShare(size(safe))}</p>
        </div>
        {scanning ? (
          <button className="plain" onClick={() => void api.cancelScan()}>
            {t.cleanup.stop}
          </button>
        ) : (
          <button className="plain" disabled={phase.at !== "ready"} onClick={scan}>
            {t.cleanup.rescan}
          </button>
        )}
      </header>
      <div className="body">
        <Core groups={groups} selected={selected} hover={hover} />
        <div className="list">
          {alert}
          {note && <p role="status">{note}</p>}
          {unreadable && <p>{t.cleanup.unreadable}</p>}
          {groups.map((g) => (
            <CategoryGroup
              key={g.category}
              group={g}
              selected={selected}
              busy={phase.at !== "ready"}
              onSelect={select}
              onReveal={(id) => {
                if (scanId) api.reveal(scanId, id).catch((e) => setError(t.error(toCoreError(e))));
              }}
              onDeletePackages={(item) => setAsk({ what: "packages", item })}
              onHover={(on) => setHover(on ? g.category : null)}
            />
          ))}
        </div>
      </div>
      <footer>
        <span role="status">
          {phase.at === "moving" ? (
            t.cleanup.moving(phase.done, phase.total)
          ) : phase.at === "deletingPackages" ? (
            t.cleanup.deletingPackages
          ) : (
            <>
              {t.cleanup.selected} <b>{size(total(chosen))}</b>
            </>
          )}
        </span>
        <button
          className="primary"
          disabled={phase.at !== "ready" || chosen.length === 0}
          onClick={() => setAsk({ what: "move" })}
        >
          {t.cleanup.move}
        </button>
      </footer>
      {ask?.what === "move" && (
        <ConfirmDialog
          title={t.cleanup.confirm(chosen.length, size(total(chosen)))}
          text={t.cleanup.confirmText()}
          cancel={t.cancel}
          confirm={t.cleanup.move}
          onCancel={() => setAsk(null)}
          onConfirm={move}
        />
      )}
      {ask?.what === "packages" && (
        <ConfirmDialog
          title={t.cleanup.confirmPackages(size(ask.item.bytes))}
          text={t.cleanup.confirmPackagesText}
          cancel={t.cancel}
          confirm={t.op.purgeYes}
          onCancel={() => setAsk(null)}
          onConfirm={() => deletePackages(ask.item)}
        />
      )}
    </>
  );
}
