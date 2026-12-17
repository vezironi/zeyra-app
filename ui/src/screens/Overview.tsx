import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import type { Category } from "../bindings/Category";
import type { DiskView } from "../bindings/DiskView";
import type { OperationView } from "../bindings/OperationView";
import { isSafe } from "../components/CategoryGroup";
import { CategoryTile } from "../components/Tile";
import { useI18n } from "../i18n";
import { totalBytes, type CleanupState } from "../useCleanup";
import { movedRecords } from "./History";

export function Overview(props: {
  c: CleanupState;
  onOpen: (category?: Category) => void;
  onHistory: () => void;
}) {
  const { t, size, date } = useI18n();
  const { c } = props;
  const [disk, setDisk] = useState<DiskView | null | undefined>(undefined);
  const [last, setLast] = useState<OperationView | null>(null);
  useEffect(() => {
    api.homeDisk().then(setDisk, () => setDisk(null));
    api.listHistory().then(
      (ops) => setLast(ops.find((o) => movedRecords(o).length > 0) ?? null),
      () => {},
    );
  }, []);

  const total = totalBytes(c.items);
  const scanning = c.phase.at === "scanning";
  const busy = c.phase.at === "moving" || c.phase.at === "deletingPackages";
  const done = c.phase.at === "done" ? c.phase.report : null;
  const safe = totalBytes(c.items.filter((i) => i.safety === "safe"));

  let title = t.overview.notScanned;
  let text = t.cleanup.idleText;
  if (scanning) [title, text] = [t.cleanup.scanning, t.cleanup.found(size(total))];
  else if (done) [title, text] = [t.result.title(size(done.trashedBytes)), t.result.text];
  else if (c.phase.at !== "idle")
    [title, text] =
      total > 0
        ? [t.cleanup.total(size(total)), t.cleanup.safeShare(size(safe))]
        : [t.cleanup.nothing, t.cleanup.nothingText];
  const groups = done ? [] : c.groups;

  return (
    <div className="page">
      <header className="head">
        <h1>{t.nav.overview}</h1>
        {scanning ? (
          <button className="plain" onClick={c.stop}>
            {t.cleanup.stop}
          </button>
        ) : (
          <button className="plain" disabled={busy} onClick={c.scan}>
            {c.phase.at === "idle" ? t.cleanup.scan : t.cleanup.rescan}
          </button>
        )}
      </header>
      {c.error && <p role="alert">{c.error}</p>}

      <section className="box disk">
        {disk && <Disk disk={disk} canFree={done ? 0 : total} />}
        {disk === null && <p>{t.overview.noDisk}</p>}
      </section>

      <div className="box">
        <div className="lead">
          <div aria-live="polite">
            <h2>{title}</h2>
            <p>{text}</p>
          </div>
          {!scanning && (total > 0 || done) && (
            <button className="primary" onClick={() => props.onOpen()}>
              {done ? t.overview.seeResult : t.overview.review}
            </button>
          )}
        </div>
        {groups.map((g) => (
          <button key={g.category} className="row" onClick={() => props.onOpen(g.category)}>
            <CategoryTile category={g.category} size={30} />
            <span>
              <b>{t.category[g.category].name}</b>
              <small>{`${isSafe(g) ? t.safety.safe : t.safety.review}, ${t.cleanup.items(g.items.length)}`}</small>
            </span>
            <em>{size(g.bytes)}</em>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        ))}
      </div>

      {last && (
        <div className="box">
          <button className="row" onClick={props.onHistory}>
            <span>
              <b>{t.overview.lastMove}</b>
              <small>{date(last.startedAt)}</small>
            </span>
            <em>
              {t.history.moved(
                movedRecords(last).length,
                size(movedRecords(last).reduce((s, r) => s + r.bytes, 0)),
              )}
            </em>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        </div>
      )}
    </div>
  );
}

function Disk({ disk, canFree }: { disk: DiskView; canFree: number }) {
  const { t, size } = useI18n();
  const used = disk.totalBytes - disk.freeBytes;
  const shown = Math.min(canFree, used);
  return (
    <>
      <p>
        <b>{disk.name}</b>
        <span>
          <b>{size(disk.freeBytes)}</b> <span>{t.overview.free(size(disk.totalBytes))}</span>
        </span>
      </p>
      <div className="bar" aria-hidden="true">
        <i className="used" style={{ flexGrow: used - shown }} />
        {shown > 0 && <i className="freeable" style={{ flexGrow: shown }} />}
        <i style={{ flexGrow: disk.freeBytes }} />
      </div>
      <p className="keys">
        <span className="used">{t.overview.keyUsed}</span>
        {shown > 0 && <span className="freeable">{t.overview.keyCanFree}</span>}
        <span>{t.overview.keyFree}</span>
      </p>
    </>
  );
}
