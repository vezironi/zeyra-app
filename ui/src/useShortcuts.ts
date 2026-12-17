import { useEffect, useRef } from "react";
import { SCREENS, type Screen } from "./components/Sidebar";

/** Kenar çubuğunun ilk dokuzu için `Ctrl+1…9`, Ayarlar için `Ctrl+,`. */
export function shortcutOf(s: Screen): string | undefined {
  const n = SCREENS.indexOf(s);
  if (s === "settings") return "Ctrl+,";
  return n >= 0 && n < 9 ? `Ctrl+${n + 1}` : undefined;
}

/** Tarayıcının "sayfada bul" ve yazdırma kısayolları: masaüstü uygulamada bu pencereler açılmaz. */
const isFind = (e: KeyboardEvent) =>
  e.key === "F3" || ((e.ctrlKey || e.metaKey) && !e.altKey && ["f", "g", "p"].includes(e.key.toLowerCase()));

/** Uygulama düzeyinde kısayollar. Açık bir pencere (dialog) varken ekran değişmez. */
export function useShortcuts(go: (s: Screen) => void, enabled: boolean) {
  const target = useRef(go);
  target.current = go;
  // Karşılama ekranında da geçerli.
  useEffect(() => {
    const block = (e: KeyboardEvent) => {
      if (isFind(e)) e.preventDefault();
    };
    window.addEventListener("keydown", block);
    return () => window.removeEventListener("keydown", block);
  }, []);
  useEffect(() => {
    if (!enabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return;
      if (document.querySelector("dialog[open]")) return;
      if (e.key === ",") {
        e.preventDefault();
        target.current("settings");
      } else if (/^[1-9]$/.test(e.key)) {
        const s = SCREENS[Number(e.key) - 1];
        if (s) {
          e.preventDefault();
          target.current(s);
        }
      } else if (e.key.toLowerCase() === "f") {
        // Sayfada arama varsa ona gidilir; yoksa hiçbir şey olmaz.
        const search = document.querySelector<HTMLInputElement>('main input[type="search"]');
        if (search) {
          search.focus();
          search.select();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [enabled]);
}
