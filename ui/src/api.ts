// Çekirdek komutlarının tipli sarmalayıcıları. Hiçbiri silinecek yol almaz.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { CleanReport } from "./bindings/CleanReport";
import type { CollisionChoice } from "./bindings/CollisionChoice";
import type { DiskUsage } from "./bindings/DiskUsage";
import type { DiskView } from "./bindings/DiskView";
import type { CoreError } from "./bindings/CoreError";
import type { OperationView } from "./bindings/OperationView";
import type { PurgeReport } from "./bindings/PurgeReport";
import type { RestoreResult } from "./bindings/RestoreResult";
import type { ScanEvent } from "./bindings/ScanEvent";
import type { Settings } from "./bindings/Settings";
import type { Startup } from "./bindings/Startup";

export type ScanDone = { scanId: string } | { error: CoreError };

// Her tarama kendi numarasını taşır: iptal edilenin yoldaki sonuçları yenisine karışmasın.
let currentScan = 0;

export const api = {
  startup: () => invoke<Startup>("startup"),
  disks: () => invoke<DiskView[]>("disks"),
  cachedUsage: () => invoke<DiskUsage[]>("cached_usage"),
  measureDisks: (force: boolean) => invoke<void>("measure_disks", { force }),
  onDiskUsage: (f: (u: DiskUsage) => void) => listen<DiskUsage>("disks://usage", (e) => f(e.payload)),
  startScan: () => {
    currentScan = Math.max(Date.now(), currentScan + 1);
    return invoke<void>("start_scan", { token: currentScan });
  },
  cancelScan: () => invoke<void>("cancel_scan"),
  clean: (scanId: string, itemIds: string[]) => invoke<CleanReport>("clean", { scanId, itemIds }),
  cleanSystemPackages: (scanId: string, itemId: string) =>
    invoke<number>("clean_system_packages", { scanId, itemId }),
  restore: (op: number, choice: CollisionChoice) => invoke<RestoreResult[]>("restore", { op, choice }),
  purge: (op: number) => invoke<PurgeReport>("purge", { op }),
  listHistory: () => invoke<OperationView[]>("list_history"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  reveal: (scanId: string, itemId: string) => invoke<void>("reveal", { scanId, itemId }),
  pickFolder: () => open({ directory: true, multiple: false }),
  onScanEvent: (f: (e: ScanEvent) => void) => 
    listen<{ token: number; event: ScanEvent }>("scan://event", ({ payload: p }) => {
      if (p.token === currentScan) f(p.event);
    }),
  onScanDone: (f: (e: ScanDone) => void) => 
    listen<{ token: number; result: ScanDone }>("scan://done", ({ payload: p }) => {
      if (p.token === currentScan) f(p.result);
    }),
  onCleanProgress: (f: (p: { done: number; total: number }) => void) =>
    listen<{ done: number; total: number }>("clean://progress", (e) => f(e.payload)),
};
