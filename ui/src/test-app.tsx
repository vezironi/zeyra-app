// Testlerde gerçek çekirdeğin yerini alan, olayları elle tetiklenebilen sahte api.
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { App } from "./App";
import { api, type ScanDone } from "./api";
import type { DiskUsage } from "./bindings/DiskUsage";
import type { ItemView } from "./bindings/ItemView";
import type { ScanEvent } from "./bindings/ScanEvent";
import type { Settings } from "./bindings/Settings";

export const GB = 1024 ** 3;
export const settings: Settings = { language: "tr", theme: "system", scanFolders: [], excluded: [], onboarded: true };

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
  let onEvent: (e: ScanEvent) => void = () => {};
  let onDone: (e: ScanDone) => void = () => {};
  let onUsage: (u: DiskUsage) => void = () => {};
  const off = async () => () => {};
  vi.spyOn(api, "startup").mockResolvedValue({ settings: { ...settings, ...over }, settingsWereReset: wasReset, historyWasReset: false });
  vi.spyOn(api, "onScanEvent").mockImplementation((f) => ((onEvent = f), off()));
  vi.spyOn(api, "onScanDone").mockImplementation((f) => ((onDone = f), off()));
  vi.spyOn(api, "onIndexDone").mockImplementation(off);
  vi.spyOn(api, "onDuplicatesProgress").mockImplementation(off);
  vi.spyOn(api, "onDuplicatesDone").mockImplementation(off);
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
    startScan: vi.spyOn(api, "startScan").mockResolvedValue(),
    cancelScan: vi.spyOn(api, "cancelScan").mockResolvedValue(),
    clean: vi.spyOn(api, "clean"),
    cleanSystemPackages: vi.spyOn(api, "cleanSystemPackages").mockResolvedValue(GB),
    restore: vi.spyOn(api, "restore").mockResolvedValue([]),
    purge: vi.spyOn(api, "purge").mockResolvedValue({ freedBytes: GB, failed: 0, missing: 0 }),
    listHistory: vi.spyOn(api, "listHistory").mockResolvedValue([]),
    saveSettings: vi.spyOn(api, "saveSettings").mockResolvedValue(),
    pickFolder: vi.spyOn(api, "pickFolder").mockResolvedValue("C:\\kod"),
    event: (e: ScanEvent) => act(() => onEvent(e)),
    done: (e: ScanDone) => act(() => onDone(e)),
  };
  return m;
}

export async function open() {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByRole("main");
  // Olaylar gerçekte de ancak açılış taraması başladıktan sonra gelir.
  if (screen.queryByRole("navigation")) await waitFor(() => expect(api.startScan).toHaveBeenCalled());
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
