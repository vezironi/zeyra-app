import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import type { DiskView } from "../bindings/DiskView";
import type { FileView } from "../bindings/FileView";
import type { LargeFiles as Found } from "../bindings/LargeFiles";
import type { UsageKind } from "../bindings/UsageKind";
import { FileRow, Reading, SelectionBar } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { Select } from "../components/Select";
import { useI18n } from "../i18n";
import { totalBytes } from "../useCleanup";
import { diskName, diskOfPath, type DisksState } from "../useDisks";
import type { FilesState } from "../useFiles";

const MB = 1024 ** 2;
const LIMITS = [50 * MB, 100 * MB, 500 * MB, 1024 * MB];

/** Dosyaları disklerine göre, disk sırasıyla gruplar. Diski bulunamayan dosya sona düşer. */
export function byDisk(files: FileView[], disks: DiskView[]): { disk: DiskView | undefined; files: FileView[] }[] {
  const groups = new Map<DiskView | undefined, FileView[]>();
  for (const x of files) {
    const d = diskOfPath(x.folder, disks);
    groups.set(d, [...(groups.get(d) ?? []), x]);
  }
  return [...groups].map(([disk, files]) => ({ disk, files })).sort((a, b) => order(a.disk, disks) - order(b.disk, disks));
}
const order = (d: DiskView | undefined, disks: DiskView[]) => (d ? disks.indexOf(d) : disks.length);

/** Ana disk (ev klasörünü taşıyan, listenin ilki) dışındaki dosyalar için onay uyarısı. */
export function otherDiskNote(files: FileView[], disks: DiskView[], text: (n: number, disk: string) => string): string | undefined {
  const notes = byDisk(files, disks)
    .filter((g) => g.disk && g.disk !== disks[0])
    .map((g) => text(g.files.length, diskName(g.disk!)));
  return notes.length > 0 ? notes.join(" ") : undefined;
}

/** `threshold`: ayardaki başlangıç eşiği (MB). */
export function LargeFiles({ f, d, threshold = 100 }: { f: FilesState; d: DisksState; threshold?: number }) {
  const { t, size } = useI18n();
  const disks = d.disks ?? [];
  const [mount, setMount] = useState("");
  const [found, setFound] = useState<Found | null>(null);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [limit, setLimit] = useState(threshold * MB);
  const [kind, setKind] = useState<UsageKind | "">("");

  const { read, index, version } = f;
  useEffect(() => read(false), [read]);
  const load = useCallback(() => {
    // Her yükleme yeni kimlikler verir; eski seçim geçersizdir.
    setSelected(new Set());
    api.largeFiles().then(setFound, () => setFound(null));
  }, []);
  useEffect(() => {
    if (index === "ready") load();
  }, [index, version, load]);
  const moving = useMoving(load);

  const files = found?.files ?? [];
  const kinds = [...new Set(files.map((x) => x.kind))];
  const onDisks = byDisk(files, disks).flatMap((g) => (g.disk ? [g.disk] : []));
  const shown = files.filter(
    (x) => x.bytes >= limit && (kind === "" || x.kind === kind) && (mount === "" || diskOfPath(x.folder, disks)?.mount === mount),
  );
  const row = (x: FileView) => (
    <FileRow
      key={x.id}
      file={x}
      checked={selected.has(x.id)}
      disabled={moving.busy}
      onCheck={(on) => setSelected((old) => toggled(old, x.id, on))}
      onReveal={() => void api.reveal(found!.scanId, x.id).catch(() => load())}
    />
  );
  // Görünmeyen bir seçim taşınmasın.
  const chosen = shown.filter((x) => selected.has(x.id));

  return (
    <>
      <div className="page">
        <header className="head">
          <div>
            <h1>{t.nav.large}</h1>
            <p>{index === "ready" && found ? t.files.total(shown.length, size(totalBytes(shown))) : t.files.largeText}</p>
          </div>
          <button className="plain" disabled={index !== "ready" || moving.busy} onClick={() => read(true)}>
            {t.cleanup.rescan}
          </button>
        </header>
        {moving.view}
        {index !== "ready" ? (
          <Reading progress={f.progress} />
        ) : (
          found && (
            <>
              <div className="filters">
                {onDisks.length > 1 && (
                  <Select
                    label={t.files.disk}
                    value={mount}
                    options={[{ value: "", label: t.files.allDisks }, ...onDisks.map((x) => ({ value: x.mount, label: diskName(x) }))]}
                    onChange={setMount}
                  />
                )}
                <Select
                  label={t.files.kind}
                  value={kind}
                  options={[{ value: "", label: t.files.allKinds }, ...kinds.map((k) => ({ value: k, label: t.usage[k] }))]}
                  onChange={(v) => setKind(v as UsageKind | "")}
                />
                <Select
                  label={t.files.limit}
                  value={String(limit)}
                  options={LIMITS.map((n) => ({ value: String(n), label: size(n).replace(/[.,]0 /, " ") }))}
                  onChange={(v) => setLimit(Number(v))}
                />
              </div>
              {shown.length === 0 ? (
                <p>{t.files.noLarge}</p>
              ) : mount === "" && onDisks.length > 1 ? (
                byDisk(shown, disks).map((g) => {
                  const name = g.disk ? diskName(g.disk) : t.files.otherDisk;
                  return (
                    <section key={g.disk?.mount ?? ""} className="disk-group" aria-label={name}>
                      <h2>{t.files.diskSection(name, g.files.length, size(totalBytes(g.files)))}</h2>
                      <ul className="box items files">{g.files.map(row)}</ul>
                    </section>
                  );
                })
              ) : (
                <ul className="box items files">{shown.map(row)}</ul>
              )}
            </>
          )
        )}
      </div>
      {index === "ready" && found && (
        <SelectionBar
          count={chosen.length}
          bytes={totalBytes(chosen)}
          disabled={moving.busy || chosen.length === 0}
          onMove={() =>
            moving.ask({
              scanId: found.scanId,
              ids: chosen.map((x) => x.id),
              title: t.cleanup.confirm(chosen.length, size(totalBytes(chosen))),
              note: otherDiskNote(chosen, disks, t.files.onDisk),
            })
          }
        />
      )}
    </>
  );
}

export function toggled(old: ReadonlySet<string>, id: string, on: boolean): ReadonlySet<string> {
  const next = new Set(old);
  if (on) next.add(id);
  else next.delete(id);
  return next;
}
