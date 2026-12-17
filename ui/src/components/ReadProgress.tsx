import type { DiskUsage } from "../bindings/DiskUsage";
import type { DiskView } from "../bindings/DiskView";
import { useContext } from "react";
import { LangContext, useI18n } from "../i18n";

export type Progress = { files: number; bytes: number; used: number };

/** `since` (Unix saniyesi) sonrası bitenler tam, sürenler okunduğu kadar sayılır. `used`: bu okumada
 *  gezilecek disklerin dolu alanı. `skipFrom`–`since` arasında bitmiş disklerin dizini zaten vardır;
 *  bu okuma onları atlar, paydaya da girmezler. */
export function readProgress(
  disks: DiskView[],
  usage: Record<string, DiskUsage>,
  since: number,
  skipFrom = since,
): Progress {
  let files = 0;
  let bytes = 0;
  let used = 0;
  for (const d of disks) {
    const full = d.totalBytes - d.freeBytes;
    const u = usage[d.mount];
    if (u?.finished && u.measuredAt >= skipFrom && u.measuredAt < since) continue;
    used += full;
    if (!u) continue;
    if (!u.finished) {
      files += u.files;
      bytes += u.parts.filter((p) => p.kind !== "unmeasured").reduce((n, p) => n + p.bytes, 0);
    } else if (u.measuredAt >= since) {
      files += u.files;
      bytes += full;
    }
  }
  return { files, bytes, used };
}

/** Okuma sürerken; toplam bilinmediğinden çubuk bitmeden %99'u geçmez. */
export function ReadProgress({ files, bytes, used }: Progress) {
  const { t, size } = useI18n();
  const lang = useContext(LangContext);
  const percent = used > 0 ? Math.min(99, Math.round((bytes / used) * 100)) : 0;
  return (
    <div className="read-progress">
      <div className="meter" role="progressbar" aria-label={t.files.readLabel} aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent}>
        <i style={{ width: `${percent}%` }} />
      </div>
      <small>{t.files.readProgress(files.toLocaleString(lang), size(bytes))}</small>
    </div>
  );
}
