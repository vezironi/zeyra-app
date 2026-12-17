import { ChevronRight, FolderOpen, Lock, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import type { MapEntry } from "../bindings/MapEntry";
import type { MapView } from "../bindings/MapView";
import { Reading } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { Select } from "../components/Select";
import { KindTile } from "../components/Tile";
import { toCoreError, useI18n } from "../i18n";
import { treemap } from "../treemap";
import { diskName, type DisksState } from "../useDisks";
import type { FilesState } from "../useFiles";

/** Kutularda gösterilen öğe sayısı; daha küçükleri seçilemeyecek kadar incelir. */
const BOXES = 40;

export function DiskMap(props: { f: FilesState; d: DisksState; mount: string | null; onMount: (m: string) => void }) {
  const { t, size } = useI18n();
  const { read, index, version } = props.f;
  const disks = props.d.disks ?? [];
  const mount = props.mount ?? disks[0]?.mount ?? null;
  const [view, setView] = useState<MapView | null>(null);
  const [dir, setDir] = useState(0);
  const [hover, setHover] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [picking, setPicking] = useState(false);

  useEffect(() => read(false), [read]);
  // Yeni disk veya yeni dizin: eski klasör kimliği anlamsızdır.
  useEffect(() => setDir(0), [mount, version]);

  const load = useCallback(() => {
    if (!mount) return;
    api.mapList(mount, dir).then(
      (v) => {
        setView(v);
        setError(null);
      },
      (e) => {
        setView(null);
        setError(t.error(toCoreError(e)));
      },
    );
  }, [mount, dir, t]);
  useEffect(() => {
    if (index === "ready") load();
  }, [index, version, load]);
  const moving = useMoving(load);

  async function trash(e: MapEntry) {
    setPicking(true);
    setError(null);
    try {
      const { scanId, item } = await api.mapPick(e.id);
      moving.ask({ scanId, ids: [item.id], title: t.files.confirmOne(item.label, size(item.bytes)), path: item.displayPath });
    } catch (err) {
      setError(t.error(toCoreError(err)));
      load();
    } finally {
      setPicking(false);
    }
  }

  const busy = moving.busy || picking;
  const boxes = view?.entries.slice(0, BOXES) ?? [];
  const small = (view?.bytes ?? 0) - boxes.reduce((s, e) => s + e.bytes, 0);
  const rects = treemap([...boxes.map((e) => e.bytes), ...(small > 0 ? [small] : [])], 1.25);

  return (
    <div className="panes map">
      <div className="master">
        <header className="head">
          <div>
            <h1>{t.nav.map}</h1>
            <p>{view ? size(view.bytes) : t.files.mapText}</p>
          </div>
          <button className="plain" disabled={index !== "ready" || busy} onClick={() => read(true)}>
            {t.cleanup.rescan}
          </button>
        </header>
        {disks.length > 1 && mount && (
          <div className="filters">
            <Select
              label={t.files.disk}
              value={mount}
              options={disks.map((d) => ({ value: d.mount, label: diskName(d) }))}
              onChange={props.onMount}
            />
          </div>
        )}
        {index === "ready" && view && (
          <ul aria-label={t.files.contents}>
            {view.entries.map((e) => (
              <li key={e.id} data-active={hover === e.id || undefined} onPointerEnter={() => setHover(e.id)} onPointerLeave={() => setHover(null)}>
                <Opener entry={e} onOpen={setDir}>
                  <KindTile kind={e.kind} size={26} />
                  <span>
                    <b>{e.name}</b>
                  </span>
                  <em>{e.unreadable && e.bytes === 0 ? t.files.unreadable : size(e.bytes)}</em>
                  {e.dir !== null && <ChevronRight size={15} aria-hidden="true" />}
                </Opener>
                {e.protected ? (
                  <span className="icon lock" role="img" aria-label={t.files.protected}>
                    <Lock size={14} aria-hidden="true" />
                  </span>
                ) : (
                  <button className="icon" disabled={busy} aria-label={`${t.cleanup.move}: ${e.name}`} onClick={() => void trash(e)}>
                    <Trash2 size={15} aria-hidden="true" />
                  </button>
                )}
              </li>
            ))}
            {view.restCount > 0 && <li className="rest">{t.files.rest(view.restCount, size(view.restBytes))}</li>}
          </ul>
        )}
      </div>
      <div className="pane">
        {view && index === "ready" && (
          <nav className="trail" aria-label={t.files.place}>
            {view.trail.map((s, i) => (
              <button key={s.id} disabled={i === view.trail.length - 1} onClick={() => setDir(s.id)}>
                {i === 0 ? s.name.replace(/\\$/, "") : s.name}
              </button>
            ))}
          </nav>
        )}
        {moving.view}
        {error && <p role="alert">{error}</p>}
        {index !== "ready" && <Reading progress={props.f.progress} />}
        {index === "ready" && view && view.entries.length === 0 && <p>{t.files.emptyFolder}</p>}
        {index === "ready" && view && view.entries.length > 0 && (
          <div className="treemap" aria-hidden="true">
            {rects.map((r, i) => {
              const e = boxes[i];
              return (
                <div
                  key={e?.id ?? "rest"}
                  data-kind={e?.kind ?? undefined}
                  data-hover={(e && hover === e.id) || undefined}
                  className={e ? (e.protected ? "locked" : e.dir !== null ? "dir" : "") : "rest"}
                  style={{ left: `${r.x}%`, top: `${r.y}%`, width: `${r.w}%`, height: `${r.h}%` }}
                  onPointerEnter={() => setHover(e?.id ?? null)}
                  onPointerLeave={() => setHover(null)}
                  onClick={() => e && e.dir !== null && setDir(e.dir)}
                  onDoubleClick={() => e && e.dir === null && void api.mapReveal(e.id).catch(load)}
                >
                  {r.w > 7 && r.h > 5 && (
                    <span>
                      <b>{e ? e.name : t.usage.other}</b>
                      {r.h > 9 && size(e ? e.bytes : small)}
                    </span>
                  )}
                </div>
              );
            })}
          </div>
        )}
        {view && index === "ready" && (
          <button className="link here" onClick={() => void api.mapReveal(view.entries[0]?.id ?? "").catch(load)} hidden={!view.entries.length}>
            <FolderOpen size={15} aria-hidden="true" /> {t.files.openHere}
          </button>
        )}
      </div>
    </div>
  );
}

/** Klasör satırı içeri girer; dosya satırının gidecek yeri yoktur. */
function Opener(props: { entry: MapEntry; onOpen: (dir: number) => void; children: React.ReactNode }) {
  const { dir } = props.entry;
  return dir === null ? (
    <div className="opener">{props.children}</div>
  ) : (
    <button className="opener" onClick={() => props.onOpen(dir)}>
      {props.children}
    </button>
  );
}
