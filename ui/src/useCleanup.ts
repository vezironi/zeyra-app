import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "./api";
import type { CleanReport } from "./bindings/CleanReport";
import type { ItemView } from "./bindings/ItemView";
import { groupItems, selectable } from "./components/CategoryGroup";
import { canUndo } from "./components/OperationActions";
import { formatBytes, type Lang } from "./format";
import { toCoreError } from "./i18n";
import type { Dict } from "./i18n/tr";

export type Phase =
  | { at: "idle" | "scanning" }
  | { at: "ready"; scanId: string }
  | { at: "moving"; scanId: string; done: number; total: number }
  | { at: "deletingPackages"; scanId: string }
  | { at: "done"; report: CleanReport };

export const totalBytes = (items: { bytes: number }[]) => items.reduce((sum, i) => sum + i.bytes, 0);

/** Şimdi taşınabilenler: açık bir program (ör. tarayıcı) yüzünden engellenenler "yer açılabilir"e girmez. */
export const movableBytes = (items: ItemView[]) =>
  totalBytes(items.filter((i) => !i.blockedBy && i.reversible));

/** Tarama ve taşıma durumu. Akıllı Bakım ile Temizlik aynı sonucu paylaşır.
 *  `enabled` olunca bir kez kendiliğinden tarar; taramak hiçbir şeyi değiştirmez. */
/** `autoScan` yanlışsa açılışta kendiliğinden taramaz (Ayarlar: "Açılışta tara"). */
export function useCleanup(
  enabled: boolean,
  t: Dict,
  lang: Lang,
  autoScan = true,
  /** Taşıma bitince (geri al bildirimi için). */
  onMoved?: (report: CleanReport) => void,
) {
  const moved = useRef(onMoved);
  moved.current = onMoved;
  const [phase, setPhase] = useState<Phase>({ at: "idle" });
  const [scanned, setScanned] = useState(false);
  const [items, setItems] = useState<ItemView[]>([]);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [unreadable, setUnreadable] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [undoable, setUndoable] = useState(false);
  const text = useRef(t);
  text.current = t;
  const started = useRef(false);
  const auto = useRef(autoScan);
  auto.current = autoScan;

  const fail = useCallback((e: unknown) => setError(text.current.error(toCoreError(e))), []);

  const scan = useCallback(async () => {
    setScanned(true);
    setPhase({ at: "scanning" });
    setItems([]);
    setSelected(new Set());
    setUnreadable(false);
    setError(null);
    setNote(null);
    try {
      await api.startScan();
    } catch (e) {
      setPhase({ at: "idle" });
      fail(e);
    }
  }, [fail]);

  useEffect(() => {
    if (!enabled) return;
    const subs = [
      api.onScanEvent((e) => {
        if (e.kind === "item") {
          const item = e.detail;
          setItems((old) => [...old, item]);
          if (item.safety === "safe" && selectable(item)) setSelected((old) => new Set(old).add(item.id));
        } else if (e.kind === "unreadable") {
          setUnreadable(true);
        }
      }),
      api.onScanDone((d) => {
        if ("scanId" in d) {
          setPhase({ at: "ready", scanId: d.scanId });
        } else {
          setPhase({ at: "idle" });
          if (d.error.kind !== "cancelled") fail(d.error);
        }
      }),
      api.onCleanProgress((p) => setPhase((old) => (old.at === "moving" ? { ...old, ...p } : old))),
    ];
    // Dinleyiciler hazır olmadan başlarsa ilk sonuçlar kaçar.
    void Promise.all(subs).then(() => {
      if (started.current) return;
      started.current = true;
      if (auto.current) void scan();
    });
    return () => subs.forEach((s) => void s.then((off) => off()));
  }, [enabled, fail, scan]);

  const groups = useMemo(() => groupItems(items), [items]);
  const chosen = items.filter((i) => selected.has(i.id));
  const scanId = phase.at === "ready" ? phase.scanId : null;

  async function run(total: number, clean: (scanId: string) => Promise<CleanReport>) {
    if (!scanId) return;
    setError(null);
    setPhase({ at: "moving", scanId, done: 0, total });
    try {
      const report = await clean(scanId);
      setUndoable(report.results.some((r) => r.outcome.status === "trashed"));
      setPhase({ at: "done", report });
      moved.current?.(report);
    } catch (e) {
      setPhase({ at: "ready", scanId });
      fail(e);
    }
  }

  return {
    /** Bu açılışta en az bir tarama başladı mı. */
    scanned,
    phase,
    items,
    groups,
    selected,
    chosen,
    unreadable,
    error,
    note,
    undoable,
    scan,
    stop: () => void api.cancelScan(),

    select(ids: string[], on: boolean) {
      setSelected((old) => {
        const next = new Set(old);
        for (const id of ids) on ? next.add(id) : next.delete(id);
        return next;
      });
    },

    move: () => run(chosen.length, (id) => api.clean(id, chosen.map((i) => i.id))),

    /** Bütün Güvenli öğeler; listeyi çekirdek seçer. */
    moveSafe: (count: number) => run(count, (id) => api.cleanSafe(id)),

    async deletePackages(item: ItemView) {
      if (!scanId) return;
      setError(null);
      setPhase({ at: "deletingPackages", scanId });
      try {
        const freed = await api.cleanSystemPackages(scanId, item.id);
        setNote(text.current.cleanup.packagesDone(formatBytes(freed, lang)));
      } catch (e) {
        fail(e);
      }
      // Çekirdek bu öğeyi bir kez kullandırır; yeniden denemek için tarama gerekir.
      setItems((old) => old.filter((i) => i.id !== item.id));
      setPhase({ at: "ready", scanId });
    },

    reveal(id: string) {
      if (scanId) api.reveal(scanId, id).catch(fail);
    },

    /** Geri alınan veya kalıcı silinen işlemin düğmeleri kalkar. */
    refreshUndo() {
      if (phase.at !== "done") return;
      const { op } = phase.report;
      api.listHistory().then(
        (ops) => setUndoable(canUndo(ops.find((o) => o.id === op)?.records ?? [])),
        () => {},
      );
    },
  };
}

export type CleanupState = ReturnType<typeof useCleanup>;
