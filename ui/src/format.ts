export type Lang = "tr" | "en";

const UNITS = ["B", "KB", "MB", "GB", "TB"];

export function formatBytes(bytes: number, lang: Lang): string {
  let n = bytes;
  let u = 0;
  // Bir ondalığa yuvarlanınca 1024'e ulaşan değer sonraki birimle yazılır.
  while (u < UNITS.length - 1 && Math.round(n * 10) / 10 >= 1024) {
    n /= 1024;
    u += 1;
  }
  const digits = u < 2 ? 0 : 1;
  const text = n.toLocaleString(lang, { minimumFractionDigits: digits, maximumFractionDigits: digits });
  return `${text} ${UNITS[u]}`;
}

export const formatDay = (unixSeconds: number, lang: Lang) =>
  new Date(unixSeconds * 1000).toLocaleDateString(lang, { dateStyle: "medium" });

export const formatDate = (unixSeconds: number, lang: Lang) =>
  new Date(unixSeconds * 1000).toLocaleString(lang, { dateStyle: "long", timeStyle: "short" });
