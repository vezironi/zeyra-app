import { useEffect, useReducer } from "react";
import { api } from "./api";
import type { IconKind } from "./bindings/IconKind";

/** Uygulama boyunca saklanan simgeler; `null`: simge yok. */
const cache = new Map<string, string | null>();
/** Yanıtı beklenen anahtarlar; ikinci kez istenmez. */
const pending = new Set<string>();
/** Yanıt gelince yeniden çizilecek bileşenler. */
const listeners = new Set<() => void>();
const key = (kind: IconKind, id: string) => `${kind}:${id}`;

/** Testler için. */
export function clearIcons() {
  cache.clear();
  pending.clear();
}

function request(kind: IconKind, ids: string[]) {
  for (const id of ids) pending.add(key(kind, id));
  const done = () => {
    for (const id of ids) pending.delete(key(kind, id));
    listeners.forEach((f) => f());
  };
  api.icons(kind, ids).then(
    (icons) => {
      ids.forEach((id, n) => cache.set(key(kind, id), icons[n] ?? null));
      done();
    },
    // Başarısız istek önbelleğe yazılmaz; sonraki çizimde yeniden denenir.
    done,
  );
}

/** Verilen kimliklerin simgeleri. Bilinmeyenler tek toplu istekle alınır; yanıt hangi
 *  bileşen istemiş olursa olsun, simgeyi bekleyen bütün bileşenleri yeniden çizer. */
export function useIcons(kind: IconKind, ids: string[]): Record<string, string | null> {
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  useEffect(() => {
    listeners.add(redraw);
    return () => void listeners.delete(redraw);
  }, []);

  const missing = ids.filter((id) => !cache.has(key(kind, id)) && !pending.has(key(kind, id)));
  const wanted = missing.join("\n");
  useEffect(() => {
    if (wanted) request(kind, wanted.split("\n"));
  }, [kind, wanted]);

  return Object.fromEntries(ids.map((id) => [id, cache.get(key(kind, id)) ?? null]));
}
