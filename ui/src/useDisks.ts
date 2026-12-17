import { useCallback, useEffect, useState } from "react";
import { api } from "./api";
import type { DiskUsage } from "./bindings/DiskUsage";
import type { DiskView } from "./bindings/DiskView";

/** `Oyunlar (D:)`; adı yoksa yalnızca `D:`. */
export function diskName(d: DiskView): string {
  const mount = d.mount.replace(/\\$/, "");
  return d.label ? `${d.label} (${mount})` : mount;
}

/** Diskler ve neyle dolu oldukları. Önce saklanan ölçüm görünür, eskiyse arka planda yenilenir. */
export function useDisks(enabled: boolean) {
  const [disks, setDisks] = useState<DiskView[] | null>(null);
  const [usage, setUsage] = useState<Record<string, DiskUsage>>({});

  const load = useCallback(() => api.disks().then(setDisks, () => setDisks([])), []);

  useEffect(() => {
    if (!enabled) return;
    void load();
    const sub = api.onDiskUsage((u) => setUsage((old) => ({ ...old, [u.mount]: u })));
    const saved = api.cachedUsage().then(
      // Canlı sonuç daha önce geldiyse o kazanır.
      (list) => setUsage((live) => ({ ...Object.fromEntries(list.map((u) => [u.mount, u])), ...live })),
      () => {},
    );
    void Promise.all([sub, saved]).then(() => api.measureDisks(false));
    return () => void sub.then((off) => off());
  }, [enabled, load]);

  const remeasure = useCallback(() => {
    void load();
    void api.measureDisks(true);
  }, [load]);

  return { disks, usage, remeasure };
}

export type DisksState = ReturnType<typeof useDisks>;
