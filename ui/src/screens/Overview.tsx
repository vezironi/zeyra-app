import { ChevronRight, Copy, FileStack } from "lucide-react";
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { api } from "../api";
import { ReadProgress } from "../components/ReadProgress";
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
import { movableBytes, totalBytes, type CleanupState } from "../useCleanup";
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

  const total = movableBytes(c.items);
  const scanning = c.phase.at === "scanning";
  const busy = c.phase.at === "moving" || c.phase.at === "deletingPackages";
  const done = c.phase.at === "done" ? c.phase.report : null;
  // Başlıktaki toplamla aynı kural: açık program yüzünden bekleyenler sayılmaz.
  const safe = totalBytes(c.items.filter((i) => i.safety === "safe" && !i.blockedBy));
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
        ? // Güvenli olmayan her şey (incele, kopyalar, kalıntılar) incelemeni bekler; iki parça başlığı tutar.
          [t.cleanup.total(size(s.freeableBytes)), t.care.split(size(s.safe.bytes), size(s.freeableBytes - s.safe.bytes))]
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
            {s && s.blocked.count > 0 && <p className="note">{t.care.blocked(size(s.blocked.bytes))}</p>}
            {care.step === "disks" && (care.progress.files > 0 || care.progress.bytes > 0) && (
              <ReadProgress {...care.progress} />
            )}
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
  // Çubukta ve açıklamada üstüne gelinen ya da odaklanan tür; balon çubuğun o parçasının
  // ortasında durur, kenarlardan taşmaz. Yer her çizimde ve pencere boyu değişince ölçülür.
  const segments = useRef(new Map<string, HTMLElement>());
  const wrap = useRef<HTMLDivElement>(null);
  const bubble = useRef<HTMLDivElement>(null);
  const tipId = useId();
  const [hovered, setTip] = useState<string | null>(null);
  const [x, setX] = useState(0);
  const parts: { kind: string; label: string; bytes: number }[] = [
    ...measured.map((p) => ({ kind: p.kind, label: t.usage[p.kind], bytes: p.bytes })),
    ...(rest > 0 ? [{ kind: "unmeasured", label: t.usage.unmeasured, bytes: rest }] : []),
    { kind: "free", label: t.overview.freeSpace, bytes: disk.freeBytes },
  ];
  const current = parts.find((p) => p.kind === hovered);
  // Tür veriden kalkarsa (ör. "diğer"e katıldıysa) balon da soluklaşma da kalkar.
  const tip = current ? current.kind : null;
  const place = useCallback(() => {
    const el = tip ? segments.current.get(tip) : undefined;
    if (!el || !wrap.current) return;
    const half = (bubble.current?.offsetWidth ?? 0) / 2;
    const width = wrap.current.clientWidth;
    const center = el.offsetLeft + el.offsetWidth / 2;
    setX(width > 2 * half ? Math.min(Math.max(center, half), width - half) : center);
  }, [tip]);
  useLayoutEffect(place);
  useEffect(() => {
    if (!tip) return;
    window.addEventListener("resize", place);
    return () => window.removeEventListener("resize", place);
  }, [tip, place]);
  const hover = (kind: string) => ({
    onMouseEnter: () => setTip(kind),
    onMouseLeave: () => setTip(null),
  });
  // Klavyeyle odaklanan tür, ekran okuyucuya adını ve boyutunu söyler; yüzde ipucunda.
  const focus = (kind: string) => ({
    ...hover(kind),
    tabIndex: 0,
    role: "group",
    "aria-label": (() => {
      const p = parts.find((x) => x.kind === kind);
      return p ? `${p.label}: ${size(p.bytes)}` : undefined;
    })(),
    onFocus: () => setTip(kind),
    onBlur: () => setTip(null),
    "aria-describedby": tip === kind ? tipId : undefined,
  });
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
      <div className="bar-wrap" ref={wrap}>
        <div className={tip ? "bar hovering" : "bar"} aria-hidden="true">
          {parts.map((p) => (
            <i
              key={p.kind}
              data-testid={`segment-${p.kind}`}
              data-kind={p.kind === "free" ? undefined : p.kind}
              className={[p.kind === "free" ? "free" : "", tip === p.kind ? "on" : ""].join(" ").trim() || undefined}
              style={{ flexGrow: p.bytes }}
              ref={(el) => {
                if (el) segments.current.set(p.kind, el);
                else segments.current.delete(p.kind);
              }}
              {...hover(p.kind)}
            />
          ))}
        </div>
        {current && (
          <div className="disk-tip" role="tooltip" id={tipId} ref={bubble} style={{ left: x }}>
            <b>
              <i data-kind={current.kind === "free" ? undefined : current.kind} className={current.kind === "free" ? "free" : undefined} />
              {current.label}
            </b>
            <span>
              {size(current.bytes)} · {t.health.percent(Math.round((current.bytes / Math.max(1, disk.totalBytes)) * 100))}
            </span>
          </div>
        )}
      </div>
      {usage && (
        <dl>
          {measured.map((p) => (
            <div key={p.kind} data-kind={p.kind} {...focus(p.kind)}>
              <dt>{t.usage[p.kind]}</dt>
              <dd>{size(p.bytes)}</dd>
            </div>
          ))}
          {usage.finished && rest > 0 && (
            <div data-kind="unmeasured" {...focus("unmeasured")}>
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
