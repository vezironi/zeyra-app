import { act, screen, within } from "@testing-library/react";
import { mockApi, open, openHome } from "../test-app";

afterEach(() => vi.restoreAllMocks());

/** Elle çözülen söz: yükleme anını yakalamak için. */
function later<T>() {
  let done!: (v: T) => void;
  const promise = new Promise<T>((r) => (done = r));
  return { promise, done: (v: T) => act(async () => done(v)) };
}
const nav = (name: RegExp) => within(screen.getByRole("navigation")).getByRole("button", { name });
const skeleton = (name: string) => screen.queryByRole("status", { name });
const expectRows = (name: string) => {
  const s = skeleton(name);
  expect(s).toHaveAttribute("aria-busy", "true");
  expect(s!.querySelectorAll(".skeleton-row").length).toBeGreaterThan(2);
};

test("Bilgisayar Sağlığı yüklenirken iskelet gösterir", async () => {
  const m = mockApi();
  const health = later<Awaited<ReturnType<typeof m.health>>>();
  const items = later<Awaited<ReturnType<typeof m.startupItems>>>();
  m.health.mockReturnValue(health.promise);
  m.startupItems.mockReturnValue(items.promise);
  const user = await open();
  await user.click(nav(/^Bilgisayar Sağlığı/));
  expectRows("Programlar yükleniyor");
  expectRows("Başlangıç öğeleri yükleniyor");
  await health.done({ memoryTotal: 1, memoryUsed: 0, cpu: null, programs: [], taskManager: false });
  await items.done([]);
  expect(skeleton("Programlar yükleniyor")).toBeNull();
  expect(skeleton("Başlangıç öğeleri yükleniyor")).toBeNull();
});

test("Koruma güvenlik durumu okunurken iskelet gösterir", async () => {
  const m = mockApi();
  const sec = later<Awaited<ReturnType<typeof m.security>>>();
  m.security.mockReturnValue(sec.promise);
  const user = await open();
  await user.click(nav(/^Koruma ve Gizlilik/));
  expectRows("Güvenlik durumu okunuyor");
  await sec.done({ items: [], readable: true, canOpen: true });
  expect(skeleton("Güvenlik durumu okunuyor")).toBeNull();
});

test("Geçmiş yüklenirken iskelet gösterir", async () => {
  const m = mockApi();
  const ops = later<Awaited<ReturnType<typeof m.listHistory>>>();
  const user = await open();
  m.listHistory.mockReturnValue(ops.promise);
  await user.click(nav(/^Geçmiş/));
  expectRows("Geçmiş yükleniyor");
  await ops.done([]);
  expect(skeleton("Geçmiş yükleniyor")).toBeNull();
});

test("Ana Sayfa kartları yüklenirken iskelet gösterir", async () => {
  const m = mockApi();
  const health = later<Awaited<ReturnType<typeof m.health>>>();
  const apps = later<Awaited<ReturnType<typeof m.apps>>>();
  m.health.mockReturnValue(health.promise);
  m.apps.mockReturnValue(apps.promise);
  await openHome();
  expectRows("Programlar yükleniyor");
  expectRows("Uygulamalar yükleniyor");
  await health.done({ memoryTotal: 1, memoryUsed: 0, cpu: null, programs: [], taskManager: false });
  await apps.done([]);
  expect(skeleton("Programlar yükleniyor")).toBeNull();
  expect(skeleton("Uygulamalar yükleniyor")).toBeNull();
});
