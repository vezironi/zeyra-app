import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import type { LargeFiles as Found } from "../bindings/LargeFiles";
import type { UsageKind } from "../bindings/UsageKind";
import { FileRow, Reading, SelectionBar } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { Select } from "../components/Select";
import { useI18n } from "../i18n";
import { totalBytes } from "../useCleanup";
import type { FilesState } from "../useFiles";

const MB = 1024 ** 2;
const LIMITS = [50 * MB, 100 * MB, 500 * MB, 1024 * MB];

/** `threshold`: ayardaki başlangıç eşiği (MB). */
export function LargeFiles({ f, threshold = 100 }: { f: FilesState; threshold?: number }) {
  const { t, size } = useI18n();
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
  const shown = files.filter((x) => x.bytes >= limit && (kind === "" || x.kind === kind));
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
              ) : (
                <ul className="box items files">
                  {shown.map((x) => (
                    <FileRow
                      key={x.id}
                      file={x}
                      checked={selected.has(x.id)}
                      disabled={moving.busy}
                      onCheck={(on) => setSelected((old) => toggled(old, x.id, on))}
                      onReveal={() => void api.reveal(found.scanId, x.id).catch(() => load())}
                    />
                  ))}
                </ul>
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
