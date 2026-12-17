import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import type { AppEntry } from "../bindings/AppEntry";
import { GB, item, mockApi, open, summaryOf } from "../test-app";

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const entry = (o: Partial<AppEntry> & { id: string; name: string }): AppEntry => ({
  publisher: "Yayıncı",
  bytes: GB,
  installed: "2025-12-03",
  kind: "desktop",
  ...o,
});
const LIST = [
  entry({ id: "hkcu:a", name: "Deneme", bytes: 2 * GB }),
  entry({ id: "hkcu:b", name: "Spotify", bytes: 5 * GB }),
  entry({ id: "hkcu:c", name: "Boyutsuz", bytes: null }),
];
const nav = (name: RegExp) => within(screen.getByRole("navigation")).getByRole("button", { name });
const rows = () => within(screen.getByRole("list", { name: "Kurulu uygulamalar" })).getAllByRole("listitem");

async function go(m = mockApi(), list = LIST) {
  m.apps.mockResolvedValue(list);
  m.removalPlan.mockResolvedValue({ removes: ["Deneme"], blockedBy: null });
  const user = await open();
  await user.click(nav(/^Uygulamalar/));
  await screen.findByText(list[1]!.name);
  return { user, m };
}

test("listeler ve arar", async () => {
  const { user } = await go();
  expect(rows()).toHaveLength(3);
  await user.type(screen.getByRole("searchbox", { name: "Ara" }), "spo");
  expect(rows()).toHaveLength(1);
  expect(rows()[0]).toHaveTextContent("Spotify");
});

test("boyuta göre sıralar, boyutsuzlar sonda", async () => {
  const { user } = await go();
  await user.click(screen.getByRole("radio", { name: "Boyut" }));
  expect(rows().map((r) => within(r).getByRole("heading").textContent)).toEqual(["Spotify", "Deneme", "Boyutsuz"]);
});

test("onay geri alınamaz olduğunu söyler", async () => {
  const { user, m } = await go();
  await user.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  expect(m.removalPlan).toHaveBeenCalledWith("hkcu:a");
  const d = within(await screen.findByRole("dialog"));
  expect(d.getByText("Deneme kaldırılsın mı?")).toBeInTheDocument();
  expect(d.getByText(/geri alınamaz/)).toBeInTheDocument();
});

test("Linux'ta silinecek bütün paketleri listeler", async () => {
  const m = mockApi();
  const { user } = await go(m, [entry({ id: "apt:a", name: "Deneme", kind: "apt" }), ...LIST.slice(1)]);
  m.removalPlan.mockResolvedValue({ removes: ["a", "b"], blockedBy: null });
  await user.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  const list = within(await screen.findByRole("list", { name: "Silinecek paketler" }));
  expect(list.getAllByRole("listitem").map((x) => x.textContent)).toEqual(["a", "b"]);
});

test("temel paket etkileniyorsa kaldırma kapalıdır", async () => {
  const m = mockApi();
  const { user } = await go(m);
  m.removalPlan.mockResolvedValue({ removes: ["a", "b"], blockedBy: "b" });
  await user.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  const d = within(await screen.findByRole("dialog"));
  expect(d.getByText("b sistemin temel parçası; kaldırılamaz.")).toBeInTheDocument();
  expect(d.getByRole("button", { name: "Kaldır" })).toBeDisabled();
});

test("uygulama gidene kadar bekler, sonra seçilmemiş kalıntıları gösterir", async () => {
  const m = mockApi();
  const { user } = await go(m);
  m.stillInstalled.mockResolvedValueOnce(true).mockResolvedValue(false);
  m.leftovers.mockResolvedValue({
    scanId: "K",
    items: [item({ id: "k1", label: "Deneme", category: "leftover", safety: "review", displayPath: "C:\\AppData\\Deneme" })],
  });
  await user.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" }));
  expect(m.uninstall).toHaveBeenCalledWith("hkcu:a");
  expect(await screen.findByText("Deneme kaldırıldı.", {}, { timeout: 4000 })).toBeInTheDocument();
  expect(await screen.findByRole("checkbox", { name: /C:\\AppData\\Deneme/ }, { timeout: 5000 })).not.toBeChecked();
}, 10_000);

test("iki dakika sonra hâlâ kuruluysa yeniden kontrol önerir", async () => {
  const m = mockApi();
  await go(m);
  m.stillInstalled.mockResolvedValue(true);
  fireEvent.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  fireEvent.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" }));
  vi.useFakeTimers();
  await act(async () => {
    for (let n = 0; n < 62; n++) await vi.advanceTimersByTimeAsync(2000);
  });
  expect(screen.getByText("Deneme hâlâ kurulu görünüyor.")).toBeInTheDocument();
  expect(m.stillInstalled.mock.calls.length).toBeLessThanOrEqual(61);
  m.stillInstalled.mockResolvedValue(false);
  fireEvent.click(screen.getByRole("button", { name: "Yeniden kontrol et" }));
  await act(async () => vi.advanceTimersByTimeAsync(10));
  expect(screen.getByText("Deneme kaldırıldı.")).toBeInTheDocument();
});

test("Akıllı Bakım kalıntıları gösterir ve Uygulamalar'a götürür", async () => {
  const m = mockApi();
  m.careSummary.mockImplementation(async () => summaryOf([item({ id: "npm" })], { leftovers: { count: 1, bytes: GB } }));
  const user = await open();
  m.done({ scanId: "s1" });
  const row = await within(screen.getByRole("main")).findByRole("button", { name: /^Kaldırılan uygulamaların kalıntıları/ });
  await user.click(row);
  expect(screen.getByRole("heading", { level: 1, name: "Uygulamalar" })).toBeInTheDocument();
});

test("kalıntılar, kaldırıcı dosyalarını silmeyi bitirsin diye biraz sonra aranır", async () => {
  const m = mockApi();
  const { user } = await go(m);
  await user.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" }));
  await screen.findByText("Deneme kaldırıldı.");
  const before = m.leftovers.mock.calls.length;
  await new Promise((r) => setTimeout(r, 500));
  expect(m.leftovers.mock.calls.length).toBe(before);
  await waitFor(() => expect(m.leftovers.mock.calls.length).toBe(before + 1), { timeout: 4000 });
}, 10_000);

test("uygulamaların simgeleri gösterilir, olmayanın harfli karesi", async () => {
  const m = mockApi();
  m.icons.mockImplementation(async (_k, ids) => ids.map((id) => (id === "hkcu:b" ? "data:image/png;base64,QQ==" : null)));
  await go(m);
  const spotify = rows().find((r) => r.textContent?.includes("Spotify"))!;
  expect(await within(spotify).findByRole("presentation")).toHaveAttribute("src", "data:image/png;base64,QQ==");
  const deneme = rows().find((r) => r.textContent?.includes("Deneme"))!;
  expect(within(deneme).getByText("D")).toBeInTheDocument();
});

test("çok uygulama için simgeler tek istekle alınır", async () => {
  const m = mockApi();
  const many = Array.from({ length: 40 }, (_, n) => entry({ id: `hkcu:${n}`, name: `Uygulama ${n}` }));
  await go(m, many);
  // Ana Sayfa en büyük üçünü zaten istedi; kalanlar tek istekle gelir, hiçbiri iki kez istenmez.
  await waitFor(() => expect(new Set(m.icons.mock.calls.flatMap((c) => c[1])).size).toBe(40));
  expect(m.icons.mock.calls.flatMap((c) => c[1])).toHaveLength(40);
  expect(m.icons.mock.calls.length).toBeLessThanOrEqual(2);
});

test("liste gelene kadar iskelet satırlar gösterilir", async () => {
  const m = mockApi();
  let done: (l: AppEntry[]) => void = () => {};
  m.apps.mockReturnValue(new Promise((r) => (done = r)));
  const user = await open();
  await user.click(nav(/^Uygulamalar/));
  const sk = screen.getByRole("status", { name: "Uygulamalar yükleniyor" });
  expect(sk).toHaveAttribute("aria-busy", "true");
  expect(sk.querySelectorAll(".skeleton-row").length).toBeGreaterThan(3);
  await act(async () => done(LIST));
  expect(screen.queryByRole("status", { name: "Uygulamalar yükleniyor" })).toBeNull();
  expect(rows()).toHaveLength(3);
});

test("beklerken geçen süre görünür ve bekleme bırakılabilir", async () => {
  const m = mockApi();
  await go(m);
  m.stillInstalled.mockResolvedValue(true);
  fireEvent.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  const remove = within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" });
  vi.useFakeTimers();
  fireEvent.click(remove);
  await act(async () => {
    for (let n = 0; n < 42; n++) await vi.advanceTimersByTimeAsync(1000);
  });
  expect(screen.getByText("0:42")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Beklemeyi bırak" }));
  const calls = m.stillInstalled.mock.calls.length;
  await act(async () => vi.advanceTimersByTimeAsync(10_000));
  expect(m.stillInstalled.mock.calls.length).toBe(calls);
  expect(screen.getByText("Deneme hâlâ kurulu görünüyor.")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Yeniden kontrol et" })).toBeInTheDocument();
  expect(screen.queryByText("0:52")).toBeNull();
});

test("kaldırıcı açıkken bekleme bırakılırsa kaldırıcı kapanınca denetim başlamaz", async () => {
  const m = mockApi();
  await go(m);
  let closed!: () => void;
  m.uninstall.mockImplementation(() => new Promise<void>((r) => (closed = r)));
  fireEvent.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  fireEvent.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" }));
  fireEvent.click(await screen.findByRole("button", { name: "Beklemeyi bırak" }));
  await act(async () => closed());
  expect(m.stillInstalled).not.toHaveBeenCalled();
  expect(screen.getByText("Deneme hâlâ kurulu görünüyor.")).toBeInTheDocument();
});

test("ekran kapanırken süren denetim yeni yoklama başlatmaz", async () => {
  const m = mockApi();
  await go(m);
  let answer!: (still: boolean) => void;
  m.stillInstalled.mockImplementation(() => new Promise((r) => (answer = r)));
  fireEvent.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  fireEvent.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" }));
  await waitFor(() => expect(m.stillInstalled).toHaveBeenCalledTimes(1));
  fireEvent.click(nav(/^Geçmiş/));
  vi.useFakeTimers();
  await act(async () => answer(true));
  await act(async () => vi.advanceTimersByTimeAsync(5000));
  expect(m.stillInstalled).toHaveBeenCalledTimes(1);
});

test("yeniden kontrol, geçen süreyi sıfırdan başlatır", async () => {
  const m = mockApi();
  await go(m);
  m.stillInstalled.mockResolvedValue(true);
  fireEvent.click(screen.getByRole("button", { name: "Deneme kaldır" }));
  const remove = within(await screen.findByRole("dialog")).getByRole("button", { name: "Kaldır" });
  vi.useFakeTimers();
  fireEvent.click(remove);
  await act(async () => {
    for (let n = 0; n < 30; n++) await vi.advanceTimersByTimeAsync(1000);
  });
  fireEvent.click(screen.getByRole("button", { name: "Beklemeyi bırak" }));
  m.stillInstalled.mockImplementation(() => new Promise(() => {}));
  fireEvent.click(screen.getByRole("button", { name: "Yeniden kontrol et" }));
  await act(async () => vi.advanceTimersByTimeAsync(1000));
  expect(screen.getByText("0:01")).toBeInTheDocument();
});
