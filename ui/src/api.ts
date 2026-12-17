// Çekirdek komutlarının tipli sarmalayıcıları. Hiçbiri silinecek yol almaz.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { AppEntry } from "./bindings/AppEntry";
import type { CareSummary } from "./bindings/CareSummary";
import type { CleanReport } from "./bindings/CleanReport";
import type { CollisionChoice } from "./bindings/CollisionChoice";
import type { DiskUsage } from "./bindings/DiskUsage";
import type { DiskView } from "./bindings/DiskView";
import type { CoreError } from "./bindings/CoreError";
import type { Duplicates } from "./bindings/Duplicates";
import type { Health } from "./bindings/Health";
import type { IconKind } from "./bindings/IconKind";
import type { LargeFiles } from "./bindings/LargeFiles";
import type { Leftovers } from "./bindings/Leftovers";
import type { MapPick } from "./bindings/MapPick";
import type { MapView } from "./bindings/MapView";
import type { MoveWarning } from "./bindings/MoveWarning";
import type { OperationView } from "./bindings/OperationView";
import type { PrivacyScan } from "./bindings/PrivacyScan";
import type { PurgeReport } from "./bindings/PurgeReport";
import type { RemovalPlan } from "./bindings/RemovalPlan";
import type { RestoreResult } from "./bindings/RestoreResult";
import type { ScanEvent } from "./bindings/ScanEvent";
import type { SecurityStatus } from "./bindings/SecurityStatus";
import type { Settings } from "./bindings/Settings";
import type { Startup } from "./bindings/Startup";
import type { StartupItem } from "./bindings/StartupItem";

export type ScanDone = { scanId: string } | { error: CoreError };

// Her tarama kendi numarasını taşır: iptal edilenin yoldaki sonuçları yenisine karışmasın.
let currentScan = 0;

export const api = {
  startup: () => invoke<Startup>("startup"),
  disks: () => invoke<DiskView[]>("disks"),
  cachedUsage: () => invoke<DiskUsage[]>("cached_usage"),
  measureDisks: (force: boolean) => invoke<void>("measure_disks", { force }),
  onDiskUsage: (f: (u: DiskUsage) => void) => listen<DiskUsage>("disks://usage", (e) => f(e.payload)),
  buildIndex: (force: boolean) => invoke<void>("build_index", { force }),
  onIndexDone: (f: () => void) => listen("index://done", () => f()),
  largeFiles: () => invoke<LargeFiles>("large_files"),
  findDuplicates: () => invoke<void>("find_duplicates"),
  cancelDuplicates: () => invoke<void>("cancel_duplicates"),
  duplicates: () => invoke<Duplicates>("duplicates"),
  onDuplicatesProgress: (f: (p: { done: number; total: number }) => void) =>
    listen<{ done: number; total: number }>("duplicates://progress", (e) => f(e.payload)),
  /** `false`: arama durduruldu. */
  onDuplicatesDone: (f: (found: boolean) => void) => listen<boolean>("duplicates://done", (e) => f(e.payload)),
  mapList: (mount: string, dir: number) => invoke<MapView>("map_list", { mount, dir }),
  mapPick: (id: string) => invoke<MapPick>("map_pick", { id }),
  moveWarnings: (scanId: string, itemIds: string[]) =>
    invoke<MoveWarning[]>("move_warnings", { scanId, itemIds }),
  mapReveal: (id: string) => invoke<void>("map_reveal", { id }),
  startScan: () => {
    currentScan = Math.max(Date.now(), currentScan + 1);
    return invoke<void>("start_scan", { token: currentScan });
  },
  cancelScan: () => invoke<void>("cancel_scan"),
  clean: (scanId: string, itemIds: string[]) => invoke<CleanReport>("clean", { scanId, itemIds }),
  /** Güncel Temizlik taramasındaki bütün Güvenli öğeler; listeyi çekirdek seçer. */
  cleanSafe: (scanId: string) => invoke<CleanReport>("clean_safe", { scanId }),
  security: () => invoke<SecurityStatus>("security"),
  openSecurity: () => invoke<void>("open_security"),
  privacyScan: () => invoke<PrivacyScan>("privacy_scan"),
  /** Yol değil kimlik gönderilir. */
  icons: (kind: IconKind, ids: string[]) => invoke<(string | null)[]>("icons", { kind, ids }),
  selfStartup: () => invoke<boolean>("self_startup"),
  setSelfStartup: (on: boolean) => invoke<void>("set_self_startup", { on }),
  apps: () => invoke<AppEntry[]>("apps"),
  removalPlan: (id: string) => invoke<RemovalPlan>("removal_plan", { id }),
  /** Kaldırıcı kapanınca döner; uygulama gerçekten gitti mi, `stillInstalled` söyler. */
  uninstall: (id: string) => invoke<void>("uninstall", { id }),
  stillInstalled: (id: string) => invoke<boolean>("still_installed", { id }),
  leftovers: () => invoke<Leftovers>("leftovers"),
  health: () => invoke<Health>("health"),
  openTaskManager: () => invoke<void>("open_task_manager"),
  startupItems: () => invoke<StartupItem[]>("startup_items"),
  /** Yalnızca son listedeki öğe; değişmişse `itemChanged` hatası gelir. */
  setStartup: (id: string, enabled: boolean) => invoke<StartupItem>("set_startup", { id, enabled }),
  careSummary: () => invoke<CareSummary>("care_summary"),
  cleanSystemPackages: (scanId: string, itemId: string) =>
    invoke<number>("clean_system_packages", { scanId, itemId }),
  /** `lang`: kopya olarak geri alınan dosyanın adındaki söz bu dilde yazılır. */
  restore: (op: number, choice: CollisionChoice, lang: "tr" | "en" = "tr") =>
    invoke<RestoreResult[]>("restore", { op, choice, lang }),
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
