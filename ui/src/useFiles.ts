import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";

type Duplicates = { at: "none" | "ready" } | { at: "searching"; done: number; total: number };

/** Disk dizini ve kopya araması. App düzeyinde durur ki ekran değişince iş yarıda kalmasın. */
export function useFiles(enabled: boolean) {
  const [index, setIndex] = useState<"none" | "reading" | "ready">("none");
  /** Her yeni dizinde artar; ekranlar listelerini buna göre yeniler. */
  const [version, setVersion] = useState(0);
  const [duplicates, setDuplicates] = useState<Duplicates>({ at: "none" });
  const asked = useRef(false);

  useEffect(() => {
    if (!enabled) return;
    const subs = [
      api.onIndexDone(() => {
        setIndex("ready");
        setVersion((v) => v + 1);
      }),
      api.onDuplicatesProgress((p) => setDuplicates({ at: "searching", ...p })),
      api.onDuplicatesDone((found) => setDuplicates({ at: found ? "ready" : "none" })),
    ];
    return () => subs.forEach((s) => void s.then((off) => off()));
  }, [enabled]);

  const read = useCallback((force: boolean) => {
    if (asked.current && !force) return;
    asked.current = true;
    setIndex("reading");
    setDuplicates({ at: "none" });
    void api.buildIndex(force);
  }, []);

  const search = useCallback(() => {
    setDuplicates({ at: "searching", done: 0, total: 0 });
    void api.findDuplicates();
  }, []);

  return { index, version, read, duplicates, search };
}

export type FilesState = ReturnType<typeof useFiles>;
