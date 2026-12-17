// Testlerde gerçek çekirdeğin yerini alan, olayları elle tetiklenebilen sahte api.
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { App } from "./App";
import { api, type ScanDone } from "./api";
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
  const off = async () => () => {};
  vi.spyOn(api, "startup").mockResolvedValue({ settings: { ...settings, ...over }, settingsWereReset: wasReset, historyWasReset: false });
  vi.spyOn(api, "onScanEvent").mockImplementation((f) => ((onEvent = f), off()));
  vi.spyOn(api, "onScanDone").mockImplementation((f) => ((onDone = f), off()));
  vi.spyOn(api, "onCleanProgress").mockImplementation(off);
  const m = {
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
  return user;
}

/** Uygulamayı açar, tarar ve verilen öğelerle bitirir. */
export async function scanned(m: ReturnType<typeof mockApi>, items: ItemView[]) {
  const user = await open();
  await user.click(screen.getByRole("button", { name: "Tara" }));
  for (const i of items) m.event({ kind: "item", detail: i });
  m.done({ scanId: "s1" });
  return user;
}
