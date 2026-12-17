import { screen, waitFor, within } from "@testing-library/react";
import { GB, mockApi, open, openHome, settings } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const goSettings = async (user: Awaited<ReturnType<typeof openHome>>) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Ayarlar/ }));

test("yeni ayarlar gösterilir ve kaydedilir", async () => {
  const m = mockApi();
  const user = await openHome();
  await goSettings(user);
  await user.click(screen.getByRole("combobox", { name: "Büyük dosya eşiği" }));
  await user.click(screen.getByRole("option", { name: "500 MB" }));
  await waitFor(() => expect(m.saveSettings).toHaveBeenLastCalledWith({ ...settings, largeThresholdMb: 500 }));
  await user.click(screen.getByRole("switch", { name: "Açılışta tara" }));
  await waitFor(() => expect(m.saveSettings).toHaveBeenLastCalledWith({ ...settings, largeThresholdMb: 500, scanOnStart: false }));
  await user.click(screen.getByRole("combobox", { name: "Boş yer uyarısı" }));
  await user.click(screen.getByRole("option", { name: "%15" }));
  await user.click(screen.getByRole("combobox", { name: "Virüs tanımı uyarısı" }));
  await user.click(screen.getByRole("option", { name: "14 gün" }));
  await waitFor(() =>
    expect(m.saveSettings).toHaveBeenLastCalledWith({ ...settings, largeThresholdMb: 500, scanOnStart: false, lowSpacePercent: 15, definitionsMaxDays: 14 }),
  );
});

test("bilgisayarla başlama sistemden okunur ve yazılır", async () => {
  const m = mockApi();
  const user = await openHome();
  await goSettings(user);
  const sw = await screen.findByRole("switch", { name: "Bilgisayar açılınca başlat" });
  expect(sw).toHaveAttribute("aria-checked", "false");
  await user.click(sw);
  expect(m.setSelfStartup).toHaveBeenCalledWith(true);
  expect(sw).toHaveAttribute("aria-checked", "true");
});

test("açılışta tarama kapalıysa hiçbir tarama kendiliğinden başlamaz", async () => {
  const m = mockApi({ scanOnStart: false });
  const user = await openHome();
  await new Promise((r) => setTimeout(r, 300));
  expect(m.startScan).not.toHaveBeenCalled();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Akıllı Bakım/ }));
  await user.click(screen.getByRole("button", { name: "Bakımı başlat" }));
  expect(m.startScan).toHaveBeenCalledTimes(1);
});

test("Ana Sayfa boş yer uyarısını ayardan alır", async () => {
  const disk = [{ mount: "C:\\", label: "", totalBytes: 100 * GB, freeBytes: 12 * GB }];
  const m = mockApi({ lowSpacePercent: 15 });
  m.disks.mockResolvedValue(disk);
  await openHome();
  expect(await screen.findByText("C: diskinde %12 boş yer kaldı.")).toBeInTheDocument();
});

test("Ana Sayfa varsayılan eşikte %12 boş yer için uyarmaz", async () => {
  const m = mockApi();
  m.disks.mockResolvedValue([{ mount: "C:\\", label: "", totalBytes: 100 * GB, freeBytes: 12 * GB }]);
  await openHome();
  await screen.findByRole("listitem", { name: "C:" });
  expect(screen.queryByText(/boş yer kaldı/)).toBeNull();
});

test("Büyük Dosyalar ekranı eşiği ayardan alır", async () => {
  const m = mockApi({ largeThresholdMb: 500 });
  vi.spyOn((await import("../api")).api, "largeFiles").mockResolvedValue({ scanId: "L", files: [] });
  const user = await open();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Büyük Dosyalar/ }));
  await m.indexDone();
  expect(await screen.findByRole("combobox", { name: "En küçük boyut" })).toHaveTextContent("500 MB");
});

test("büyük dosya eşiği değişince bakım özeti yeniden istenir", async () => {
  const m = mockApi();
  const user = await openHome();
  await goSettings(user);
  await waitFor(() => expect(m.saveSettings).not.toHaveBeenCalled());
  const before = m.careSummary.mock.calls.length;
  await user.click(screen.getByRole("combobox", { name: "Büyük dosya eşiği" }));
  await user.click(screen.getByRole("option", { name: "500 MB" }));
  await waitFor(() => expect(m.careSummary.mock.calls.length).toBeGreaterThan(before));
});

test("kaydedilen ayardan sonra kısa bir onay görünür", async () => {
  mockApi();
  const user = await openHome();
  await goSettings(user);
  await user.click(screen.getByRole("switch", { name: "Açılışta tara" }));
  // Canlı bölge hep yerinde; içine "Kaydedildi" gelir ve kısa süre sonra gider.
  const region = within(screen.getByRole("heading", { level: 1, name: "Ayarlar" }).parentElement!).getByRole("status");
  expect(await within(region).findByText("Kaydedildi")).toBeInTheDocument();
  await waitFor(() => expect(within(region).queryByText("Kaydedildi")).toBeNull(), { timeout: 2500 });
});

test("bilgisayarla başlama hata verirse yazılır ve gerçek durum yeniden okunur", async () => {
  const m = mockApi();
  let fail!: (e: unknown) => void;
  m.setSelfStartup.mockImplementation(() => new Promise((_, rej) => (fail = rej)));
  const user = await openHome();
  await goSettings(user);
  const sw = await screen.findByRole("switch", { name: "Bilgisayar açılınca başlat" });
  await user.click(sw);
  expect(sw).toHaveAttribute("aria-busy", "true");
  const reads = m.selfStartup.mock.calls.length;
  fail({ kind: "io", detail: "erişim engellendi" });
  const startup = screen.getByRole("region", { name: "Başlangıç" });
  expect(await within(startup).findByRole("alert")).toHaveTextContent("erişim engellendi");
  await waitFor(() => expect(m.selfStartup.mock.calls.length).toBe(reads + 1));
  expect(sw).toHaveAttribute("aria-checked", "false");
  expect(sw).not.toHaveAttribute("aria-busy");
});

test("klasör seçme penceresi açıkken ikinci kez açılamaz", async () => {
  const m = mockApi();
  let pick!: (v: string | null) => void;
  m.pickFolder.mockImplementation(() => new Promise((r) => (pick = r)));
  const user = await openHome();
  await goSettings(user);
  const add = within(screen.getByRole("region", { name: "Proje klasörleri" })).getByRole("button", { name: "Klasör ekle" });
  await user.click(add);
  await user.click(add);
  expect(m.pickFolder).toHaveBeenCalledTimes(1);
  pick("C:\\kod");
  await waitFor(() => expect(add).toBeEnabled());
});
