import { ChevronRight, Copy, FileStack } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import type { Category } from "../bindings/Category";
import type { DiskUsage } from "../bindings/DiskUsage";
import type { DiskView } from "../bindings/DiskView";
import type { ItemView } from "../bindings/ItemView";
import type { OperationView } from "../bindings/OperationView";
import type { UsagePart } from "../bindings/UsagePart";
import { isSafe } from "../components/CategoryGroup";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { CategoryTile, Tile } from "../components/Tile";
import { useI18n } from "../i18n";
import type { CareState } from "../useCare";
import { totalBytes, type CleanupState } from "../useCleanup";
import { diskName, type DisksState } from "../useDisks";
import { movedRecords } from "./History";

export function Overview(props: {
  c: CleanupState;
  d: DisksState;
  care: CareState;
  onOpen: (category?: Category) => void;
  onDuplicates: () => void;
  onLarge: () => void;
  onApps: () => void;
  onHistory: () => void;
  onMap: (mount: string) => void;
}) {
  const { t, size, date } = useI18n();
  const { c, care } = props;
  const { disks, usage } = props.d;
  const [last, setLast] = useState<OperationView | null>(null);
  const [asking, setAsking] = useState(false);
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
  const working = care.step === "cleanup" || care.step === "disks" || care.step === "duplicates";
  // Özet çekirdekten gelir; bu taramanınki gelene kadar Temizlik'in kendi sonucu gösterilir.
  const s = c.phase.at === "ready" && care.summary?.scanId === c.phase.scanId ? care.summary : null;

  let title = t.overview.notScanned;
  let text = t.cleanup.idleText;
  if (working) [title, text] = [t.care.step[care.step as keyof typeof t.care.step], t.care.stepText];
  else if (scanning) [title, text] = [t.cleanup.scanning, t.cleanup.found(size(total))];
  else if (done) [title, text] = [t.result.title(size(done.trashedBytes)), t.result.text];
  else if (s)
    [title, text] =
      s.freeableBytes > 0
        ? [t.cleanup.total(size(s.freeableBytes)), t.care.split(size(s.safe.bytes), size(s.review.bytes))]
        : [t.cleanup.nothing, t.cleanup.nothingText];
  else if (c.phase.at !== "idle")
    [title, text] =
      total > 0
        ? [t.cleanup.total(size(total)), t.cleanup.safeShare(size(safe))]
        : [t.cleanup.nothing, t.cleanup.nothingText];
  const groups = done ? [] : c.groups;
  const canMove = !working && s !== null && s.safe.count > 0;

  return (
    <div className="page">
      <header className="head">
        <h1>{t.nav.overview}</h1>
        {working ? (
          <button className="plain" onClick={care.stop}>
            {t.files.stop}
          </button>
        ) : scanning ? (
          <button className="plain" onClick={c.stop}>
            {t.cleanup.stop}
          </button>
        ) : (
          <button className="plain" disabled={busy} onClick={care.start}>
            {t.care.start}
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
          {!scanning && ((s ? s.freeableBytes : total) > 0 || done) && (
            <span className="lead-buttons">
              <button className={canMove ? "plain" : "primary"} onClick={() => props.onOpen()}>
                {done ? t.overview.seeResult : t.overview.review}
              </button>
              {canMove && (
                <button className="primary" onClick={() => setAsking(true)}>
                  {t.care.moveSafe}
                </button>
              )}
            </span>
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
        {!done && (
          <button className="row" onClick={props.onDuplicates}>
            <Tile icon={Copy} color="#3fa35b" size={30} />
            <span>
              <b>{t.care.duplicates}</b>
              <small>
                {care.summary?.duplicates
                  ? t.files.waste(care.summary.duplicates.count, size(care.summary.duplicates.bytes))
                  : t.care.notSearched}
              </small>
            </span>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        )}
        {!done && care.summary?.leftovers && care.summary.leftovers.count > 0 && (
          <button className="row" onClick={props.onApps}>
            <CategoryTile category="leftover" size={30} />
            <span>
              <b>{t.apps.careRow}</b>
              <small>{`${t.safety.review}, ${t.cleanup.items(care.summary.leftovers.count)}`}</small>
            </span>
            <em>{size(care.summary.leftovers.bytes)}</em>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        )}
        {!done && care.summary?.large && care.summary.large.count > 0 && (
          <button className="row" onClick={props.onLarge}>
            <Tile icon={FileStack} color="#2e9bc6" size={30} />
            <span>
              <b>{t.care.alsoLarge(care.summary.large.count)}</b>
              <small>{t.care.largeText}</small>
            </span>
            <em>{size(care.summary.large.bytes)}</em>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        )}
      </div>
      {asking && s && (
        <ConfirmDialog
          title={t.cleanup.confirm(s.safe.count, size(s.safe.bytes))}
          text={t.care.confirmText()}
          cancel={t.cancel}
          confirm={t.cleanup.move}
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void c.moveSafe(s.safe.count);
          }}
        />
      )}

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
export function diskOf(item: ItemView, disks: DiskView[]): DiskView | undefined {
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

/** Bir diskin satırı; Akıllı Bakım ve Ana Sayfa aynı görünümü kullanır. */
export function Disk(props: { disk: DiskView; usage?: DiskUsage; canFree: number; onMap: () => void }) {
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
