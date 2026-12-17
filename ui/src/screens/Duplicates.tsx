import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import type { DuplicateGroup } from "../bindings/DuplicateGroup";
import type { Duplicates as Found } from "../bindings/Duplicates";
import type { FileView } from "../bindings/FileView";
import { FileRow, Reading, SelectionBar } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { useI18n } from "../i18n";
import { totalBytes } from "../useCleanup";
import type { FilesState } from "../useFiles";
import { toggled } from "./LargeFiles";

const PAGE = 100;
const waste = (g: DuplicateGroup) => g.bytesEach * (g.files.length - 1);

/** Kopyalamak çoğu zaman tarihi korur; tarih eşitse kopya adı taşımayan özgün sayılır. */
const COPY_NAME = /( \(\d+\)|[ _-]+(kopya|copy)( ?\(?\d+\)?)?)(\.[^.]*)?$|^copy of /i;
function original(a: FileView, b: FileView): boolean {
  const copies = [a, b].map((x) => COPY_NAME.test(x.name));
  return copies[0] !== copies[1] ? !copies[0] : a.name.length + a.folder.length < b.name.length + b.folder.length;
}

export function Duplicates({ f }: { f: FilesState }) {
  const { t, size } = useI18n();
  const [found, setFound] = useState<Found | null>(null);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [limit, setLimit] = useState(PAGE);

  const { read, index, duplicates, search } = f;
  useEffect(() => read(false), [read]);
  const [asked, setAsked] = useState(false);
  useEffect(() => {
    // İlk gelişte kendiliğinden arar; durdurulursa yeniden başlatmak kullanıcıya kalır.
    if (index === "ready" && duplicates.at === "none" && !asked) search();
    if (index === "ready") setAsked(true);
  }, [index, duplicates.at, asked, search]);

  const load = useCallback(() => {
    setSelected(new Set());
    api.duplicates().then(setFound, () => setFound(null));
  }, []);
  useEffect(() => {
    if (duplicates.at === "ready") load();
  }, [duplicates.at, load]);
  const moving = useMoving(load);

  const groups = duplicates.at === "ready" ? (found?.groups ?? []) : [];
  const chosen = groups.flatMap((g) => g.files).filter((x) => selected.has(x.id));

  /** Ekrandaki her grupta `better` olanı bırakır, kalanını seçer. Görünmeyen gruba dokunmaz. */
  const keep = (better: (a: FileView, b: FileView) => boolean) =>
    setSelected(
      new Set(
        groups.slice(0, limit).flatMap((g) => {
          const stays = g.files.reduce((best, x) => (better(x, best) || (x.modified === best.modified && original(x, best)) ? x : best));
          return g.files.filter((x) => x !== stays).map((x) => x.id);
        }),
      ),
    );

  return (
    <>
      <div className="page">
        <header className="head">
          <div>
            <h1>{t.nav.duplicates}</h1>
            <p>
              {groups.length > 0
                ? t.files.waste(groups.length, size(groups.reduce((s, g) => s + waste(g), 0)))
                : t.files.duplicatesText}
            </p>
          </div>
          {duplicates.at === "searching" ? (
            <button className="plain" onClick={() => void api.cancelDuplicates()}>
              {t.files.stop}
            </button>
          ) : (
            <button className="plain" disabled={index !== "ready" || moving.busy} onClick={search}>
              {t.files.search}
            </button>
          )}
        </header>
        {moving.view}
        {index !== "ready" && <Reading progress={f.progress} />}
        {index === "ready" && duplicates.at === "searching" && (
          <div className="box waiting" role="status">
            <i className="spinner" aria-hidden="true" />
            <b>{t.files.comparing}</b>
            <p>{duplicates.total > 0 ? t.files.compared(size(duplicates.done), size(duplicates.total)) : t.files.comparingText}</p>
          </div>
        )}
        {duplicates.at === "ready" && found && groups.length === 0 && <p>{t.files.noDuplicates}</p>}
        {groups.length > 0 && (
          <div className="filters">
            <button className="plain" disabled={moving.busy} onClick={() => keep((a, b) => a.modified < b.modified)}>
              {t.files.keepOldest}
            </button>
            <button className="plain" disabled={moving.busy} onClick={() => keep((a, b) => a.modified > b.modified)}>
              {t.files.keepNewest}
            </button>
            <button className="link" disabled={selected.size === 0} onClick={() => setSelected(new Set())}>
              {t.files.clear}
            </button>
          </div>
        )}
        {groups.slice(0, limit).map((g) => {
          const left = g.files.filter((x) => !selected.has(x.id));
          return (
            <section key={g.files[0]!.id} aria-label={g.files[0]!.name}>
              <h2>{t.files.copies(g.files.length, size(waste(g)))}</h2>
              <ul className="box items files">
                {g.files.map((x) => (
                  <FileRow
                    key={x.id}
                    file={x}
                    checked={selected.has(x.id)}
                    // Grubun sonuncusu hep kalır; aynı kuralı çekirdek de uygular.
                    disabled={moving.busy || (left.length === 1 && left[0] === x)}
                    onCheck={(on) => setSelected((old) => toggled(old, x.id, on))}
                    onReveal={() => void api.reveal(found!.scanId, x.id).catch(() => load())}
                  />
                ))}
              </ul>
            </section>
          );
        })}
        {groups.length > limit && (
          <button className="plain more" onClick={() => setLimit(limit + PAGE)}>
            {t.files.more(groups.length - limit)}
          </button>
        )}
      </div>
      {groups.length > 0 && (
        <SelectionBar
          count={chosen.length}
          bytes={totalBytes(chosen)}
          disabled={moving.busy || chosen.length === 0}
          onMove={() =>
            moving.ask({
              scanId: found!.scanId,
              ids: chosen.map((x) => x.id),
              title: t.cleanup.confirm(chosen.length, size(totalBytes(chosen))),
            })
          }
        />
      )}
    </>
  );
}
