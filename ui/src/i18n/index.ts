import { createContext, useContext } from "react";
import type { CoreError } from "../bindings/CoreError";
import { formatBytes, formatDate, formatDay, type Lang } from "../format";
import { en } from "./en";
import { tr } from "./tr";

/** Ayarda dil yoksa sistem dili; Türkçe dışındaki her dil İngilizce açılır. */
export function resolveLang(setting: string | null, system = navigator.language): Lang {
  const wanted = (setting ?? system).toLowerCase();
  return wanted === "tr" || wanted.startsWith("tr-") ? "tr" : "en";
}

export const LangContext = createContext<Lang>("tr");

export function useI18n() {
  const lang = useContext(LangContext);
  return {
    t: lang === "tr" ? tr : en,
    size: (bytes: number) => formatBytes(bytes, lang),
    day: (unixSeconds: number) => formatDay(unixSeconds, lang),
    date: (unixSeconds: number) => formatDate(unixSeconds, lang),
  };
}

/** Komut hatası çekirdekten gelmediyse de gösterilebilir olsun. */
export function toCoreError(e: unknown): CoreError {
  if (e && typeof e === "object" && "kind" in e) return e as CoreError;
  return { kind: "io", detail: String(e) };
}
