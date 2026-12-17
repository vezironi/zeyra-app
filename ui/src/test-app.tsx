// Testlerde gerçek çekirdeğin yerini alan, olayları elle tetiklenebilen sahte api.
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { App } from "./App";
import { api, type ScanDone } from "./api";
import { clearIcons } from "./useIcons";
import type { CareSummary } from "./bindings/CareSummary";
import type { DiskUsage } from "./bindings/DiskUsage";
import type { ItemView } from "./bindings/ItemView";
import type { ScanEvent } from "./bindings/ScanEvent";
import type { Settings } from "./bindings/Settings";

export const GB = 1024 ** 3;
export const settings: Settings = {
  language: "tr",
  theme: "system",
  scanFolders: [],
  excluded: [],
  onboarded: true,
  largeThresholdMb: 100,
  scanOnStart: true,
  lowSpacePercent: 10,
  definitionsMaxDays: 7,
  autoUpdate: true,
};

export const item = (o: Partial<ItemView> & { id: string }): ItemView => ({
  category: "browserCache",
  safety: "safe",
  label: o.id,
  displayPath: `C:\\x\\${o.id}`,
  bytes: GB,
  blockedBy: null,
  reversible: true,
  ...o,
});

export function mockApi(over: Partial<Settings> = {}, wasReset = false) {
  clearIcons();
  let onEvent: (e: ScanEvent) => void = () => {};
  let onDone: (e: ScanDone) => void = () => {};
  let onUsage: (u: DiskUsage) => void = () => {};
  let onIndex = () => {};
  let onDuplicates: (found: boolean) => void = () => {};
  // Gerçek çekirdek gibi özeti son taramanın öğelerinden çıkarır.
  let seen: ItemView[] = [];
  const off = async () => () => {};
  vi.spyOn(api, "startup").mockResolvedValue({ settings: { ...settings, ...over }, settingsWereReset: wasReset, historyWasReset: false });
  vi.spyOn(api, "onScanEvent").mockImplementation((f) => ((onEvent = f), off()));
  vi.spyOn(api, "onScanDone").mockImplementation((f) => ((onDone = f), off()));
  vi.spyOn(api, "onIndexDone").mockImplementation((f) => ((onIndex = f), off()));
  vi.spyOn(api, "onDuplicatesProgress").mockImplementation(off);
  vi.spyOn(api, "onDuplicatesDone").mockImplementation((f) => ((onDuplicates = f), off()));
  vi.spyOn(api, "onCleanProgress").mockImplementation(off);
  vi.spyOn(api, "onDiskUsage").mockImplementation((f) => ((onUsage = f), off()));
  const m = {
    cachedUsage: vi.spyOn(api, "cachedUsage").mockResolvedValue([]),
    measureDisks: vi.spyOn(api, "measureDisks").mockResolvedValue(),
    usage: (u: DiskUsage) => act(() => onUsage(u)),
    disks: vi.spyOn(api, "disks").mockResolvedValue([
      { mount: "C:\\", label: "", totalBytes: 500 * GB, freeBytes: 200 * GB },
      { mount: "D:\\", label: "Oyunlar", totalBytes: 1000 * GB, freeBytes: 750 * GB },
    ]),
    startScan: vi.spyOn(api, "startScan").mockImplementation(async () => void (seen = [])),
    buildIndex: vi.spyOn(api, "buildIndex").mockResolvedValue(),
    findDuplicates: vi.spyOn(api, "findDuplicates").mockResolvedValue(),
    careSummary: vi.spyOn(api, "careSummary").mockImplementation(async () => summaryOf(seen)),
    cleanSafe: vi.spyOn(api, "cleanSafe"),
    indexDone: () => act(async () => onIndex()),
    duplicatesDone: (found = true) => act(async () => onDuplicates(found)),
    health: vi.spyOn(api, "health").mockResolvedValue({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: null, programs: [], taskManager: true }),
    openTaskManager: vi.spyOn(api, "openTaskManager").mockResolvedValue(),
    startupItems: vi.spyOn(api, "startupItems").mockResolvedValue([]),
    setStartup: vi.spyOn(api, "setStartup"),
    apps: vi.spyOn(api, "apps").mockResolvedValue([]),
    removalPlan: vi.spyOn(api, "removalPlan"),
    uninstall: vi.spyOn(api, "uninstall").mockResolvedValue(),
    stillInstalled: vi.spyOn(api, "stillInstalled").mockResolvedValue(false),
    leftovers: vi.spyOn(api, "leftovers").mockResolvedValue({ scanId: "K", items: [] }),
    security: vi.spyOn(api, "security").mockResolvedValue({ items: [], readable: true, canOpen: true }),
    openSecurity: vi.spyOn(api, "openSecurity").mockResolvedValue(),
    privacyScan: vi.spyOn(api, "privacyScan").mockResolvedValue({ scanId: "P", items: [] }),
    moveWarnings: vi.spyOn(api, "moveWarnings").mockResolvedValue([]),
    icons: vi.spyOn(api, "icons").mockImplementation(async (_kind, ids) => ids.map(() => null)),
    selfStartup: vi.spyOn(api, "selfStartup").mockResolvedValue(false),
    setSelfStartup: vi.spyOn(api, "setSelfStartup").mockResolvedValue(),
    cancelScan: vi.spyOn(api, "cancelScan").mockResolvedValue(),
    clean: vi.spyOn(api, "clean"),
    cleanSystemPackages: vi.spyOn(api, "cleanSystemPackages").mockResolvedValue(GB),
    restore: vi.spyOn(api, "restore").mockResolvedValue([]),
    purge: vi.spyOn(api, "purge").mockResolvedValue({ freedBytes: GB, failed: 0, missing: 0 }),
    listHistory: vi.spyOn(api, "listHistory").mockResolvedValue([]),
    saveSettings: vi.spyOn(api, "saveSettings").mockResolvedValue(),
    pickFolder: vi.spyOn(api, "pickFolder").mockResolvedValue("C:\\kod"),
    event: (e: ScanEvent) =>
      act(() => {
        if (e.kind === "item") seen.push(e.detail);
        onEvent(e);
      }),
    done: (e: ScanDone) => act(() => onDone(e)),
  };
  return m;
}

const sum = (items: ItemView[]) => ({ count: items.length, bytes: items.reduce((s, i) => s + i.bytes, 0) });
const pick = (i: ItemView) => i.safety === "safe" && !i.blockedBy && i.reversible;

export function summaryOf(items: ItemView[], over: Partial<CareSummary> = {}): CareSummary {
  const blocked = (i: ItemView) => !!i.blockedBy || !i.reversible;
  const s = {
    scanId: "s1",
    safe: sum(items.filter(pick)),
    review: sum(items.filter((i) => !pick(i) && !blocked(i))),
    blocked: sum(items.filter(blocked)),
    duplicates: null,
    leftovers: null,
    large: null,
    ...over,
  };
  return { ...s, freeableBytes: s.safe.bytes + s.review.bytes + (s.duplicates?.bytes ?? 0) + (s.leftovers?.bytes ?? 0) };
}

/** Uygulamayı açar ve Ana Sayfa'da bırakır. */
export async function openHome() {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByRole("main");
  // Olaylar gerçekte de ancak açılış taraması başladıktan sonra gelir (açılışta tarama açıksa).
  const scanOnStart = (await api.startup()).settings.scanOnStart;
  if (screen.queryByRole("navigation") && scanOnStart) await waitFor(() => expect(api.startScan).toHaveBeenCalled());
  return user;
}

/** Uygulamayı açar ve Akıllı Bakım'a geçer (Ana Sayfa'dan önceki testlerin başlangıcı). */
export async function open() {
  const user = await openHome();
  const nav = screen.queryByRole("navigation");
  if (nav) await user.click(within(nav).getByRole("button", { name: /^Akıllı Bakım/ }));
  return user;
}

/** Uygulamayı açar, açılış taramasını verilen öğelerle bitirir ve Temizlik ekranına geçer. */
export async function scanned(m: ReturnType<typeof mockApi>, items: ItemView[]) {
  const user = await open();
  for (const i of items) m.event({ kind: "item", detail: i });
  m.done({ scanId: "s1" });
  await goCleanup(user);
  return user;
}

export const goCleanup = (user: Awaited<ReturnType<typeof open>>) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Temizlik/ }));
