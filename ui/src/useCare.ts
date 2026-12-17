import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import type { CareSummary } from "./bindings/CareSummary";
import type { CleanupState } from "./useCleanup";
import type { DisksState } from "./useDisks";
import type { FilesState } from "./useFiles";

export type CareStep = "idle" | "cleanup" | "disks" | "duplicates" | "ready";

/** Akıllı Bakım: Temizlik taraması, disk dizini ve kopya karşılaştırması; özeti çekirdek verir.
 *  App düzeyinde durur ki ekran değişince iş yarıda kalmasın. */
export function useCare(c: CleanupState, f: FilesState, d: DisksState) {
  const [stage, setStage] = useState<"off" | "indexing" | "comparing">("off");
  const [summary, setSummary] = useState<CareSummary | null>(null);
  /** Bakım başladığındaki dizin sürümü; ondan yenisi gelince kopyalar aranır. */
  const from = useRef(0);

  const asked = useRef(0);
  const refresh = useCallback(() => {
    // Yanıtlar sırasız gelebilir; yalnızca son isteğinki gösterilir.
    const n = ++asked.current;
    api.careSummary().then((s) => n === asked.current && setSummary(s), () => {});
  }, []);

  const start = useCallback(() => {
    from.current = f.version;
    setStage("indexing");
    d.reload();
    void c.scan();
    // Kaldırılan uygulamaların kalıntıları; özete İncele olarak girer.
    api.leftovers().then(refresh, () => {});
    // Bu gezi disk ölçümünü de yayar; ayrıca ölçmek diskleri iki kez gezerdi.
    f.read(true);
  }, [c, d, f, refresh]);

  /** Temizlik taraması ve kopya araması durur. Disk gezisi yalnızca okur; sürerse sonucu beklenmez. */
  const stop = useCallback(() => {
    setStage("off");
    c.stop();
    void api.cancelDuplicates();
  }, [c]);

  const { index, version, search } = f;
  useEffect(() => {
    if (stage === "indexing" && index === "ready" && version > from.current) {
      search();
      setStage("comparing");
    }
  }, [stage, index, version, search]);

  useEffect(() => {
    if (stage === "comparing" && f.duplicates.at !== "searching" && c.phase.at !== "scanning") setStage("off");
  }, [stage, f.duplicates.at, c.phase.at]);

  // Herhangi bir araç yeni sonuç verince özet yenilenir: Temizlik bitince, yeni disk dizini ya da kopya
  // sonucu gelince. Bakım durdurulmuş ya da açılışta tarama kapalı olsa da (Temizlik taraması yokken) böyle.
  const at = c.phase.at;
  const dupAt = f.duplicates.at;
  useEffect(() => {
    if (at === "ready" || at === "done" || version > 0 || dupAt === "ready") refresh();
  }, [at, dupAt, version, refresh]);

  let step: CareStep = summary ? "ready" : "idle";
  if (stage !== "off") step = at === "scanning" ? "cleanup" : stage === "indexing" ? "disks" : "duplicates";

  return { step, summary, start, stop, refresh, progress: f.progress };
}

export type CareState = ReturnType<typeof useCare>;
