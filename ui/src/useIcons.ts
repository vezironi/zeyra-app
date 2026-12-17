import { useEffect, useState } from "react";
import { api } from "./api";
import type { IconKind } from "./bindings/IconKind";

/** Uygulama boyunca saklanan simgeler; `null`: simge yok. */
const cache = new Map<string, string | null>();
const key = (kind: IconKind, id: string) => `${kind}:${id}`;

/** Testler için. */
export function clearIcons() {
  cache.clear();
}

/** Verilen kimliklerin simgeleri. Bilinmeyenler tek toplu istekle alınır. */
export function useIcons(kind: IconKind, ids: string[]): Record<string, string | null> {
  const [, setVersion] = useState(0);
  const missing = ids.filter((id) => !cache.has(key(kind, id)));
  const wanted = missing.join("\n");

  useEffect(() => {
    if (!wanted) return;
    const list = wanted.split("\n");
    let live = true;
    // Aynı anda ikinci istek gitmesin.
    for (const id of list) cache.set(key(kind, id), null);
    api.icons(kind, list).then(
      (icons) => {
        list.forEach((id, n) => cache.set(key(kind, id), icons[n] ?? null));
        if (live) setVersion((v) => v + 1);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [kind, wanted]);

  return Object.fromEntries(ids.map((id) => [id, cache.get(key(kind, id)) ?? null]));
}
