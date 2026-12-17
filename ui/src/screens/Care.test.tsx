import { act, screen, waitFor, within } from "@testing-library/react";
import { api } from "../api";
import type { CareSummary } from "../bindings/CareSummary";
import { GB, goCleanup, item, mockApi, open, summaryOf } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const nav = (name: string | RegExp) => within(screen.getByRole("navigation")).getByRole("button", { name });
const start = () => screen.getByRole("button", { name: "Bakımı başlat" });

/** Açılış taraması bir güvenli ve bir İncele öğesiyle biter. */
async function opened(m = mockApi()) {
  vi.spyOn(api, "largeFiles").mockResolvedValue({ scanId: "L", files: [] });
  const user = await open();
  m.event({ kind: "item", detail: item({ id: "npm", category: "packageCache", bytes: 4 * GB }) });
  m.event({ kind: "item", detail: item({ id: "eski", category: "temp", safety: "review" }) });
  m.done({ scanId: "s1" });
  await screen.findByText("5,0 GB yer açılabilir");
  return user;
}

test("bakım üç taramayı sırayla çalıştırır ve diskleri bir kez gezer", async () => {
  const m = mockApi();
  const user = await opened(m);
  m.startScan.mockClear();
  m.measureDisks.mockClear();
  await user.click(start());
  expect(m.startScan).toHaveBeenCalledTimes(1);
  expect(m.buildIndex).toHaveBeenCalledWith(true);
  expect(m.measureDisks).not.toHaveBeenCalled();
  expect(m.findDuplicates).not.toHaveBeenCalled();
  m.done({ scanId: "s2" });
  await m.indexDone();
  expect(m.findDuplicates).toHaveBeenCalledTimes(1);
  m.careSummary.mockClear();
  await m.duplicatesDone();
  await waitFor(() => expect(m.careSummary).toHaveBeenCalled());
  expect(start()).toBeEnabled();
});

const startGone = () => expect(screen.queryByRole("button", { name: "Bakımı başlat" })).toBeNull();

test("bakım sürerken yeniden başlatılamaz, ekran değişince iş sürer", async () => {
  const m = mockApi();
  const user = await opened(m);
  await user.click(start());
  startGone();
  expect(screen.getByText("Önbellekler taranıyor")).toBeInTheDocument();
  await goCleanup(user);
  m.done({ scanId: "s2" });
  await user.click(nav(/^Akıllı Bakım/));
  expect(screen.getByText("Diskler okunuyor")).toBeInTheDocument();
  startGone();
  await m.indexDone();
  expect(screen.getByText("Kopyalar karşılaştırılıyor")).toBeInTheDocument();
});

test("onay çekirdeğin sayılarını gösterir ve yalnızca tarama kimliğini yollar", async () => {
  const m = mockApi();
  m.careSummary.mockResolvedValue(summaryOf([], { safe: { count: 3, bytes: 6.1 * GB } }));
  m.cleanSafe.mockResolvedValue({
    op: 7,
    trashedBytes: 6.1 * GB,
    unlocated: 0,
    results: [{ itemId: "npm", displayPath: "npm", bytes: 6.1 * GB, outcome: { status: "trashed" } }],
  });
  const user = await open();
  m.done({ scanId: "s1" });
  await user.click(await screen.findByRole("button", { name: "Güvenli olanları çöpe taşı" }));
  const dialog = within(screen.getByRole("dialog"));
  expect(dialog.getByText("3 öğe, 6,1 GB çöpe taşınsın mı?")).toBeInTheDocument();
  expect(dialog.getByText(/İncelenecekler, kopyalar ve büyük dosyalar taşınmaz/)).toBeInTheDocument();
  await user.click(dialog.getByRole("button", { name: "Çöpe taşı" }));
  expect(m.cleanSafe).toHaveBeenCalledWith("s1");
  expect(m.clean).not.toHaveBeenCalled();
  expect(await screen.findByText("6,1 GB çöpe taşındı")).toBeInTheDocument();
});

test("güvenli öğe yoksa taşıma düğmesi yoktur", async () => {
  const m = mockApi();
  await open();
  m.event({ kind: "item", detail: item({ id: "eski", category: "temp", safety: "review" }) });
  m.done({ scanId: "s1" });
  await screen.findByText("1,0 GB yer açılabilir");
  expect(screen.queryByRole("button", { name: "Güvenli olanları çöpe taşı" })).toBeNull();
  expect(screen.getByRole("button", { name: "İncele ve seç" })).toBeEnabled();
});

test("kopyalar aranmadıysa sıfır değil aranmadı der", async () => {
  await opened();
  const row = within(screen.getByRole("main")).getByRole("button", { name: /^Kopyalar/ });
  expect(within(row).getByText("Aranmadı")).toBeInTheDocument();
});

test("bulunan kopyalar toplama katılır ve Kopyalar ekranını açar", async () => {
  const m = mockApi();
  m.careSummary.mockImplementation(async () =>
    summaryOf([item({ id: "npm" })], { duplicates: { count: 2, bytes: 3 * GB } }),
  );
  vi.spyOn(api, "duplicates").mockResolvedValue({ scanId: "D", groups: [] });
  const user = await open();
  m.done({ scanId: "s1" });
  expect(await screen.findByText("4,0 GB yer açılabilir")).toBeInTheDocument();
  const row = within(screen.getByRole("main")).getByRole("button", { name: /^Kopyalar/ });
  expect(within(row).getByText("2 grup, fazladan 3,0 GB")).toBeInTheDocument();
  await user.click(row);
  expect(screen.getByRole("heading", { level: 1, name: "Kopyalar" })).toBeInTheDocument();
});

test("büyük dosyalar toplama girmez, ayrı bağlantıdır", async () => {
  const m = mockApi();
  m.careSummary.mockImplementation(async () =>
    summaryOf([item({ id: "npm" })], { large: { count: 2, bytes: 40 * GB } }),
  );
  vi.spyOn(api, "largeFiles").mockResolvedValue({ scanId: "L", files: [] });
  const user = await open();
  m.done({ scanId: "s1" });
  expect(await screen.findByText("1,0 GB yer açılabilir")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Ayrıca 2 büyük dosya var/ }));
  expect(screen.getByRole("heading", { level: 1, name: "Büyük Dosyalar" })).toBeInTheDocument();
});

test("geç gelen eski özet yenisini ezmez", async () => {
  const m = mockApi();
  const replies: ((s: CareSummary) => void)[] = [];
  m.careSummary.mockImplementation(() => new Promise((r) => replies.push(r)));
  await open();
  m.done({ scanId: "s1" });
  await m.duplicatesDone();
  await waitFor(() => expect(replies).toHaveLength(2));
  const fresh = summaryOf([item({ id: "npm" })], { duplicates: { count: 2, bytes: 3 * GB } });
  await act(async () => replies[1]!(fresh));
  await act(async () => replies[0]!(summaryOf([item({ id: "npm" })])));
  const row = within(screen.getByRole("main")).getByRole("button", { name: /^Kopyalar/ });
  expect(within(row).getByText("2 grup, fazladan 3,0 GB")).toBeInTheDocument();
});

test("bakım durdurulabilir", async () => {
  const m = mockApi();
  const cancel = vi.spyOn(api, "cancelDuplicates").mockResolvedValue();
  const user = await opened(m);
  await user.click(start());
  await user.click(screen.getByRole("button", { name: "Durdur" }));
  expect(m.cancelScan).toHaveBeenCalled();
  expect(cancel).toHaveBeenCalled();
  m.done({ error: { kind: "cancelled" } });
  expect(start()).toBeEnabled();
  await m.indexDone();
  expect(m.findDuplicates).not.toHaveBeenCalled();
});

test("diskler okunurken bakım ekranı ilerlemeyi gösterir", async () => {
  const m = mockApi();
  const user = await opened(m);
  await user.click(start());
  m.done({ scanId: "s2" });
  expect(await screen.findByText("Diskler okunuyor")).toBeInTheDocument();
  await m.usage({ mount: "C:\\", finished: false, measuredAt: 0, files: 1200, parts: [{ kind: "apps", bytes: 55 * GB }] });
  expect(screen.getByRole("progressbar", { name: "Okunan" })).toHaveAttribute("aria-valuenow", "10");
});

test("alt satır başlıktaki toplamı tutar, tarayıcı yüzünden bekleyenler ayrıca söylenir", async () => {
  const m = mockApi();
  m.careSummary.mockImplementation(async () =>
    summaryOf(
      [
        item({ id: "a", category: "packageCache", bytes: GB }),
        item({ id: "b", category: "temp", safety: "review", bytes: GB }),
        item({ id: "c", category: "browserCache", bytes: GB, blockedBy: "chrome" }),
      ],
      { duplicates: { count: 1, bytes: 2 * GB } },
    ),
  );
  await open();
  m.done({ scanId: "s1" });
  expect(await screen.findByText("4,0 GB yer açılabilir")).toBeInTheDocument();
  expect(screen.getByText("1,0 GB güvenli · 3,0 GB incelemeni bekliyor")).toBeInTheDocument();
  expect(screen.getByText("1,0 GB tarayıcı kapanınca taşınabilir.")).toBeInTheDocument();
});

test("onay, Temizlik ekranındaki seçime bakılmadığını söyler", async () => {
  const user = await opened();
  await user.click(screen.getByRole("button", { name: "Güvenli olanları çöpe taşı" }));
  expect(within(await screen.findByRole("dialog")).getByText(/Temizlik ekranındaki seçim/)).toBeInTheDocument();
});

test("açılışta tarama kapalıyken disk dizini bitince özet yine istenir", async () => {
  const m = mockApi({ scanOnStart: false });
  await open();
  m.careSummary.mockClear();
  await m.indexDone();
  await waitFor(() => expect(m.careSummary).toHaveBeenCalled());
});
