// Çekirdek komutlarının tipli sarmalayıcıları. Hiçbiri silinecek yol almaz.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { CleanReport } from "./bindings/CleanReport";
import type { CollisionChoice } from "./bindings/CollisionChoice";
import type { CoreError } from "./bindings/CoreError";
import type { OperationView } from "./bindings/OperationView";
import type { PurgeReport } from "./bindings/PurgeReport";
import type { RestoreResult } from "./bindings/RestoreResult";
import type { ScanEvent } from "./bindings/ScanEvent";
import type { Settings } from "./bindings/Settings";
import type { Startup } from "./bindings/Startup";

export type ScanDone = { scanId: string } | { error: CoreError };

export const api = {
  startup: () => invoke<Startup>("startup"),
  startScan: () => invoke<void>("start_scan"),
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
  onScanEvent: (f: (e: ScanEvent) => void) => listen<ScanEvent>("scan://event", (e) => f(e.payload)),
  onScanDone: (f: (e: ScanDone) => void) => listen<ScanDone>("scan://done", (e) => f(e.payload)),
  onCleanProgress: (f: (p: { done: number; total: number }) => void) =>
    listen<{ done: number; total: number }>("clean://progress", (e) => f(e.payload)),
};
