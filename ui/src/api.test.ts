import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => undefined) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}) }));

const emit = (name: string, payload: unknown) =>
  vi.mocked(listen).mock.calls.filter(([n]) => n === name).forEach(([, f]) => f({ payload } as never));
const lastToken = () => (vi.mocked(invoke).mock.lastCall![1] as { token: number }).token;

test("eski taramanın geç gelen olayları yok sayılır", async () => {
  const events: unknown[] = [];
  const done: unknown[] = [];
  await api.onScanEvent((e) => events.push(e));
  await api.onScanDone((d) => done.push(d));
  await api.startScan();
  const old = lastToken();
  await api.startScan();
  const now = lastToken();
  expect(now).not.toBe(old);
  emit("scan://event", { token: old, event: "eski" });
  emit("scan://done", { token: old, result: { error: { kind: "cancelled" } } });
  emit("scan://event", { token: now, event: "yeni" });
  emit("scan://done", { token: now, result: { scanId: "s" } });
  expect(events).toEqual(["yeni"]);
  expect(done).toEqual([{ scanId: "s" }]);
});

test("güvenli olanları taşırken öğe listesi gönderilmez", async () => {
  await api.cleanSafe("s1");
  expect(vi.mocked(invoke).mock.lastCall).toEqual(["clean_safe", { scanId: "s1" }]);
});

test("başlangıç öğesi kimlikle değiştirilir", async () => {
  await api.setStartup("x", false);
  expect(vi.mocked(invoke).mock.lastCall).toEqual(["set_startup", { id: "x", enabled: false }]);
});

test("uygulama kimlikle kaldırılır", async () => {
  await api.uninstall("x");
  expect(vi.mocked(invoke).mock.lastCall).toEqual(["uninstall", { id: "x" }]);
});

test("gizlilik taraması çekirdekten istenir", async () => {
  await api.privacyScan();
  expect(vi.mocked(invoke).mock.lastCall).toEqual(["privacy_scan"]);
});
