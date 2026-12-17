import { screen, waitFor, within } from "@testing-library/react";
import { GB, item, mockApi, openHome, summaryOf } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const tile = (name: RegExp) => screen.getByRole("button", { name });

test("uygulama Ana Sayfa'da açılır", async () => {
  mockApi();
  await openHome();
  expect(screen.getByRole("heading", { level: 1, name: "Ana Sayfa" })).toBeInTheDocument();
  expect(within(screen.getByRole("navigation")).getByRole("button", { name: /^Ana Sayfa/ })).toHaveAttribute("aria-current", "page");
});

test("sayı kutuları ilgili sayfayı açar", async () => {
  const m = mockApi();
  m.health.mockResolvedValue({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: null, programs: [], taskManager: true });
  const user = await openHome();
  await user.click(await screen.findByRole("button", { name: /^Bellek/ }));
  expect(screen.getByRole("heading", { level: 1, name: "Bilgisayar Sağlığı" })).toBeInTheDocument();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Ana Sayfa/ }));
  await user.click(tile(/^Güvenlik/));
  expect(screen.getByRole("heading", { level: 1, name: "Koruma ve Gizlilik" })).toBeInTheDocument();
});

test("bilinmeyen değerler uydurulmaz", async () => {
  const m = mockApi();
  m.security.mockResolvedValue({ readable: false, canOpen: true, items: [] });
  await openHome();
  m.done({ scanId: "s1" });
  const security = await screen.findByRole("button", { name: /^Güvenlik/ });
  await waitFor(() => expect(within(security).getByText("—")).toBeInTheDocument());
  const files = within(screen.getByRole("region", { name: "Dosyalar" }));
  expect(await files.findAllByText("Aranmadı")).toHaveLength(3);
});

test("uyarılar yalnızca gerektiğinde çıkar", async () => {
  const m = mockApi();
  m.security.mockResolvedValue({ readable: true, canOpen: true, items: [{ check: { kind: "realTime", on: true }, level: "good" }] });
  await openHome();
  await screen.findByText("Korunuyor");
  expect(screen.queryByRole("list", { name: "Uyarılar" })).toBeNull();
});

test("diskte az yer kalınca uyarır", async () => {
  const m = mockApi();
  m.disks.mockResolvedValue([{ mount: "C:\\", label: "", totalBytes: 500 * GB, freeBytes: 40 * GB }]);
  await openHome();
  const alerts = within(await screen.findByRole("list", { name: "Uyarılar" }));
  expect(alerts.getByText("C: diskinde %8 boş yer kaldı.")).toBeInTheDocument();
});

test("ana sayfa ağır iş başlatmaz", async () => {
  const m = mockApi();
  await openHome();
  m.done({ scanId: "s1" });
  await screen.findByRole("region", { name: "Temizlik" });
  expect(m.buildIndex).not.toHaveBeenCalledWith(true);
  expect(m.findDuplicates).not.toHaveBeenCalled();
});

test("kartlar temizlik ve uygulama özetini gösterir", async () => {
  const m = mockApi();
  m.careSummary.mockImplementation(async () => summaryOf([item({ id: "npm", category: "packageCache", bytes: 4 * GB })], { large: { count: 31, bytes: 21 * GB } }));
  m.apps.mockResolvedValue([
    { id: "a", name: "Küçük", publisher: "", bytes: GB, installed: null, kind: "desktop" },
    { id: "b", name: "Büyük", publisher: "Yayıncı", bytes: 3 * GB, installed: null, kind: "desktop" },
  ]);
  await openHome();
  m.event({ kind: "item", detail: item({ id: "npm", category: "packageCache", bytes: 4 * GB }) });
  m.done({ scanId: "s1" });
  const cleanup = within(await screen.findByRole("region", { name: "Temizlik" }));
  expect(await cleanup.findByText("Paket önbellekleri")).toBeInTheDocument();
  const apps = within(screen.getByRole("region", { name: "Uygulamalar" }));
  expect((await apps.findAllByRole("heading", { level: 3 })).map((h) => h.textContent)).toEqual(["Büyük", "Küçük"]);
  const files = within(screen.getByRole("region", { name: "Dosyalar" }));
  expect(await files.findByText("31 büyük dosya")).toBeInTheDocument();
});

test("son taşıma kartı geri almayı sunar", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([
    { id: 4, startedAt: 1_766_000_000, records: [{ id: 1, displayPath: "C:\\a", bytes: GB, category: "temp", state: "trashed", reason: null }] },
  ]);
  await openHome();
  const last = within(await screen.findByRole("region", { name: "Son taşıma" }));
  expect(await last.findByRole("button", { name: "Geri al" })).toBeInTheDocument();
});

test("henüz tarama yoksa Ana Sayfa taramayı önerir", async () => {
  const m = mockApi({ scanOnStart: false });
  const user = await openHome();
  const empty = screen.getByRole("region", { name: "Henüz taranmadı" });
  expect(screen.queryByText("Temizlenecek bir şey yok")).toBeNull();
  expect(m.startScan).not.toHaveBeenCalled();
  await user.click(within(empty).getByRole("button", { name: "Şimdi tara" }));
  expect(m.startScan).toHaveBeenCalled();
  expect(await screen.findByRole("heading", { level: 1, name: "Akıllı Bakım" })).toBeInTheDocument();
  expect(screen.queryByRole("region", { name: "Henüz taranmadı" })).toBeNull();
});

test("boyutu bilinmeyen uygulamalar (Linux) Ana Sayfa kartında ada göre listelenir", async () => {
  const m = mockApi();
  const entry = (id: string, name: string) => ({ id, name, publisher: "", bytes: null, installed: null, kind: "apt" as const });
  m.apps.mockResolvedValue([entry("apt:vim", "Vim"), entry("apt:im", "ImageMagick"), entry("apt:tex", "TeXInfo")]);
  await openHome();
  const names = await screen.findAllByRole("heading", { level: 3 });
  expect(names.map((h) => h.textContent)).toEqual(["ImageMagick", "TeXInfo", "Vim"]);
});

test("disk dizini bitse de Temizlik taraması yoksa Ana Sayfa taramayı önermeyi sürdürür", async () => {
  const m = mockApi({ scanOnStart: false });
  m.careSummary.mockResolvedValue({ ...summaryOf([]), scanId: null });
  const { api } = await import("../api");
  let indexDone = () => {};
  vi.spyOn(api, "onIndexDone").mockImplementation((f) => ((indexDone = f), Promise.resolve(() => {})));
  await openHome();
  const { act } = await import("@testing-library/react");
  await act(async () => indexDone());
  await waitFor(() => expect(m.careSummary).toHaveBeenCalled());
  expect(screen.getByRole("region", { name: "Henüz taranmadı" })).toBeInTheDocument();
});

test("kart bağlantıları hangi karta ait olduklarını adlarında söyler", async () => {
  mockApi();
  await openHome();
  const card = screen.getByRole("region", { name: "Çok kaynak kullananlar" });
  expect(within(card).getByRole("button", { name: "Bilgisayar Sağlığı: Çok kaynak kullananlar" })).toBeInTheDocument();
});

test("açılışta tarama açıkken otomatik tarama başlamadan 'Henüz taranmadı' kartı görünmez", async () => {
  mockApi();
  const { api } = await import("../api");
  // Olay dinleyicisi kurulana kadar tarama başlamaz; bu arada kart yanıp sönmemeli.
  vi.spyOn(api, "onScanDone").mockImplementation(() => new Promise(() => {}));
  const { render } = await import("@testing-library/react");
  const { App } = await import("../App");
  render(<App />);
  await screen.findByRole("main");
  await new Promise((r) => setTimeout(r, 100));
  expect(screen.queryByRole("region", { name: "Henüz taranmadı" })).toBeNull();
});
