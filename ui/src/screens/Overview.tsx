import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import type { Category } from "../bindings/Category";
import type { DiskUsage } from "../bindings/DiskUsage";
import type { DiskView } from "../bindings/DiskView";
import type { ItemView } from "../bindings/ItemView";
import type { OperationView } from "../bindings/OperationView";
import type { UsagePart } from "../bindings/UsagePart";
import { isSafe } from "../components/CategoryGroup";
import { CategoryTile } from "../components/Tile";
import { useI18n } from "../i18n";
import { totalBytes, type CleanupState } from "../useCleanup";
import { diskName, type DisksState } from "../useDisks";
import { movedRecords } from "./History";

export function Overview(props: {
  c: CleanupState;
  d: DisksState;
  onOpen: (category?: Category) => void;
  onHistory: () => void;
  onMap: (mount: string) => void;
}) {
  const { t, size, date } = useI18n();
  const { c } = props;
  const { disks, usage, remeasure } = props.d;
  const [last, setLast] = useState<OperationView | null>(null);
  useEffect(() => {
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
          <button
            className="plain"
            disabled={busy}
            onClick={() => {
              remeasure();
              void c.scan();
            }}
          >
            {c.phase.at === "idle" ? t.cleanup.scan : t.cleanup.rescan}
          </button>
        )}
      </header>
      {c.error && <p role="alert">{c.error}</p>}

      {disks?.length === 0 && <p>{t.overview.noDisk}</p>}
      {disks && disks.length > 0 && (
        <ul className="box disks">
          {disks.map((d) => (
            <Disk key={d.mount} disk={d} onMap={() => props.onMap(d.mount)} usage={usage[d.mount]} canFree={done ? 0 : totalBytes(c.items.filter((i) => diskOf(i, disks) === d))} />
          ))}
        </ul>
      )}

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

/** Öğenin bulunduğu disk: yolunu içeren en uzun bağlama noktası. */
function diskOf(item: ItemView, disks: DiskView[]): DiskView | undefined {
  const inside = (d: DiskView) => {
    // Windows sürücü harfinde büyük/küçük fark etmez.
    const windows = d.mount.endsWith("\\");
    const path = windows ? item.displayPath.toLowerCase() : item.displayPath;
    const mount = windows ? d.mount.toLowerCase() : d.mount.replace(/\/?$/, "/");
    return path.startsWith(mount);
  };
  return disks.filter(inside).sort((a, b) => b.mount.length - a.mount.length)[0];
}

/** Büyükten küçüğe. Dolu alanın yüzde birinden küçük türler tek tek okunmaz; "Diğer"e katılır. */
function legible(parts: UsagePart[], used: number): UsagePart[] {
  const big = parts.filter((p) => p.kind !== "other" && p.bytes >= used / 100).sort((a, b) => b.bytes - a.bytes);
  const other = totalBytes(parts) - totalBytes(big);
  // Binde birin altı çubukta da yazıda da bir şey anlatmaz.
  return other > used / 1000 ? [...big, { kind: "other", bytes: other }] : big;
}

function Disk(props: { disk: DiskView; usage?: DiskUsage; canFree: number; onMap: () => void }) {
  const { disk, usage, canFree } = props;
  const { t, size } = useI18n();
  const used = disk.totalBytes - disk.freeBytes;
  const measured = legible((usage?.parts ?? []).filter((p) => p.kind !== "unmeasured"), used);
  const rest = Math.max(0, used - totalBytes(measured));
  const name = diskName(disk);
  return (
    <li aria-label={name}>
      <p>
        <button className="link" aria-label={t.overview.openMap(name)} onClick={props.onMap}>
          {name}
          <ChevronRight size={14} aria-hidden="true" />
        </button>
        <span>
          <b>{size(disk.freeBytes)}</b> <span>{t.overview.free(size(disk.totalBytes))}</span>
        </span>
      </p>
      <div className="bar" aria-hidden="true">
        {measured.map((p) => (
          <i key={p.kind} data-kind={p.kind} style={{ flexGrow: p.bytes }} />
        ))}
        {rest > 0 && <i data-kind="unmeasured" style={{ flexGrow: rest }} />}
        <i className="free" style={{ flexGrow: disk.freeBytes }} />
      </div>
      {usage && (
        <dl>
          {measured.map((p) => (
            <div key={p.kind} data-kind={p.kind}>
              <dt>{t.usage[p.kind]}</dt>
              <dd>{size(p.bytes)}</dd>
            </div>
          ))}
          {usage.finished && rest > 0 && (
            <div data-kind="unmeasured">
              <dt>{t.usage.unmeasured}</dt>
              <dd>{size(rest)}</dd>
            </div>
          )}
        </dl>
      )}
      {usage && !usage.finished && <p>{t.overview.measuring}</p>}
      {canFree > 0 && <p className="freeable">{t.overview.canFree(size(canFree))}</p>}
    </li>
  );
}
