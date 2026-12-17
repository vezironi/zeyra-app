import { useState } from "react";
import type { Category } from "../bindings/Category";
import type { ItemView } from "../bindings/ItemView";
import { CategoryDetail, CategoryRow } from "../components/CategoryGroup";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { ResultView } from "../components/ResultView";
import { useI18n } from "../i18n";
import { movableBytes, totalBytes, type CleanupState } from "../useCleanup";

export function Cleanup(props: {
  c: CleanupState;
  hasScanFolders: boolean;
  active: Category | null;
  onActive: (c: Category) => void;
}) {
  const { c, hasScanFolders } = props;
  const { t, size } = useI18n();
  const [ask, setAsk] = useState<{ what: "move" } | { what: "packages"; item: ItemView } | null>(null);
  const { phase, items, chosen } = c;

  if (phase.at === "done") return <ResultView report={phase.report} c={c} />;

  const alert = c.error && <p role="alert">{c.error}</p>;
  const empty = phase.at === "ready" && items.length === 0;

  if (phase.at === "idle" || empty) {
    return (
      <div className="page start">
        <header>
          <h1>{empty ? t.cleanup.nothing : t.cleanup.idleTitle}</h1>
          <p>{empty ? t.cleanup.nothingText : t.cleanup.idleText}</p>
          {!hasScanFolders && <p>{t.cleanup.foldersHint}</p>}
        </header>
        {c.note && <p role="status">{c.note}</p>}
        {alert}
        <div className="buttons">
          <button className="primary" onClick={c.scan}>
            {empty ? t.cleanup.rescan : t.cleanup.scan}
          </button>
        </div>
      </div>
    );
  }

  const scanning = phase.at === "scanning";
  const busy = phase.at !== "ready";
  const active = c.groups.find((g) => g.category === props.active) ?? c.groups[0];
  return (
    <div className="panes">
      <div className="master">
        <header className="head">
          <div>
            <h1>{t.nav.cleanup}</h1>
            <p role="status">
              {scanning ? t.cleanup.found(size(movableBytes(items))) : t.cleanup.total(size(movableBytes(items)))}
            </p>
          </div>
          {scanning ? (
            <button className="plain" onClick={c.stop}>
              {t.cleanup.stop}
            </button>
          ) : (
            <button className="plain" disabled={busy} onClick={c.scan}>
              {t.cleanup.rescan}
            </button>
          )}
        </header>
        <ul>
          {c.groups.map((g) => (
            <CategoryRow
              key={g.category}
              group={g}
              active={g === active}
              selected={c.selected}
              busy={busy}
              onSelect={c.select}
              onOpen={() => props.onActive(g.category)}
            />
          ))}
        </ul>
        <footer>
        <span role="status">
          {phase.at === "moving" ? (
            t.cleanup.moving(phase.done, phase.total)
          ) : phase.at === "deletingPackages" ? (
            t.cleanup.deletingPackages
          ) : (
            <>
              {t.cleanup.selected} <b>{size(totalBytes(chosen))}</b>
            </>
          )}
        </span>
        <button
          className="primary"
          disabled={busy || chosen.length === 0}
          onClick={() => setAsk({ what: "move" })}
        >
          {t.cleanup.move}
        </button>
        </footer>
      </div>
      <div className="pane">
        {alert}
        {c.note && <p role="status">{c.note}</p>}
        {c.unreadable && <p>{t.cleanup.unreadable}</p>}
        {active && (
          <CategoryDetail
            key={active.category}
            group={active}
            selected={c.selected}
            busy={busy}
            onSelect={c.select}
            onReveal={c.reveal}
            onDeletePackages={(item) => setAsk({ what: "packages", item })}
          />
        )}
      </div>
      {ask?.what === "move" && (
        <ConfirmDialog
          title={t.cleanup.confirm(chosen.length, size(totalBytes(chosen)))}
          text={t.cleanup.confirmText()}
          cancel={t.cancel}
          confirm={t.cleanup.move}
          onCancel={() => setAsk(null)}
          onConfirm={() => {
            setAsk(null);
            void c.move();
          }}
        />
      )}
      {ask?.what === "packages" && (
        <ConfirmDialog
          title={t.cleanup.confirmPackages(size(ask.item.bytes))}
          text={t.cleanup.confirmPackagesText}
          cancel={t.cancel}
          confirm={t.op.purgeYes}
          danger
          onCancel={() => setAsk(null)}
          onConfirm={() => {
            setAsk(null);
            void c.deletePackages(ask.item);
          }}
        />
      )}
    </div>
  );
}
