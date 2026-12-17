import { useCallback, useEffect, useRef, useState } from "react";
import { findUpdate, type FoundUpdate } from "./updater";

export type UpdateState =
  | { at: "none" }
  | { at: "found" | "installing"; update: FoundUpdate }
  | { at: "failed"; update: FoundUpdate; error: string };

/** Açılışta bir kez yeni sürüm arar. Otomatik güncelleme açıksa kurar, değilse sorar. */
export function useUpdate(enabled: boolean, auto: boolean) {
  const [state, setState] = useState<UpdateState>({ at: "none" });
  const autoAtLaunch = useRef(auto);
  autoAtLaunch.current = auto;

  const install = useCallback(async (update: FoundUpdate) => {
    setState({ at: "installing", update });
    try {
      // Başarılıysa program yeniden başlar; buraya dönülmez.
      await update.install();
    } catch (e) {
      setState({ at: "failed", update, error: String(e) });
    }
  }, []);

  useEffect(() => {
    if (!enabled) return;
    let gone = false;
    findUpdate().then(
      (u) => {
        if (gone || !u || u === "unsupported") return;
        if (autoAtLaunch.current) void install(u);
        else setState({ at: "found", update: u });
      },
      () => {},
    );
    return () => {
      gone = true;
    };
  }, [enabled, install]);

  return { state, install, dismiss: useCallback(() => setState({ at: "none" }), []) };
}

export type UpdateApi = ReturnType<typeof useUpdate>;
