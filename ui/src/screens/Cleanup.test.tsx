import { screen, waitFor, within } from "@testing-library/react";
import type { ItemResult } from "../bindings/ItemResult";
import { GB, goCleanup, item, mockApi, open, scanned } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const result = (id: string, outcome: ItemResult["outcome"]): ItemResult => ({
  itemId: id,
  displayPath: `C:\\x\\${id}`,
  bytes: GB,
  outcome,
});
const box = (name: RegExp) => screen.getByRole("checkbox", { name });
const move = () => screen.getByRole("button", { name: "Çöpe taşı" });
const dialog = () => screen.getByRole("dialog");

test("yalnızca güvenli ve engelsiz öğeler işaretli gelir", async () => {
  const user = await scanned(mockApi(), [
    item({ id: "edge" }),
    item({ id: "npm", category: "packageCache" }),
    item({ id: "eski", category: "temp", safety: "review" }),
    item({ id: "chrome", blockedBy: "Chrome" }),
  ]);
  expect(box(/^edge/)).toBeChecked();
  expect(box(/^chrome/)).not.toBeChecked();
  expect(box(/^Geçici dosyalar/)).not.toBeChecked();
  await user.click(screen.getByRole("button", { name: /^Paket önbellekleri/ }));
  expect(box(/^npm/)).toBeChecked();
  await user.click(screen.getByRole("button", { name: /^Geçici dosyalar/ }));
  expect(box(/^eski/)).not.toBeChecked();
  // Tarayıcı açıkken taşınamayan öğe yer açılabilir toplamına girmez.
  expect(screen.getByText("3,0 GB yer açılabilir")).toBeInTheDocument();
});

test("engelli öğe seçilemez, kategoriyle de seçilmez", async () => {
  const user = await scanned(mockApi(), [item({ id: "edge" }), item({ id: "chrome", blockedBy: "Chrome" })]);
  expect(box(/^chrome/)).toBeDisabled();
  expect(screen.getByText("Önce Chrome'u kapat, sonra yeniden tara.")).toBeInTheDocument();
  await user.click(box(/^Tarayıcı önbelleği/));
  await user.click(box(/^Tarayıcı önbelleği/));
  expect(box(/^edge/)).toBeChecked();
  expect(box(/^chrome/)).not.toBeChecked();
});

test("onay sayıyı ve boyutu söyler; vazgeçince hiçbir şey olmaz", async () => {
  const m = mockApi();
  const user = await scanned(m, [item({ id: "a" }), item({ id: "b" })]);
  await user.click(move());
  expect(within(dialog()).getByText("2 öğe, 2,0 GB çöpe taşınsın mı?")).toBeInTheDocument();
  await user.click(within(dialog()).getByRole("button", { name: "Vazgeç" }));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(m.clean).not.toHaveBeenCalled();
});

test("çift tıklama bir kez taşır ve sonuç nedenleri ayrı gösterir", async () => {
  const m = mockApi();
  let finish!: (r: Awaited<ReturnType<typeof m.clean>>) => void;
  m.clean.mockImplementation(() => new Promise((r) => (finish = r)));
  const user = await scanned(m, [item({ id: "a" }), item({ id: "b" }), item({ id: "c" })]);
  await user.click(move());
  await user.dblClick(within(dialog()).getByRole("button", { name: "Çöpe taşı" }));
  expect(m.clean).toHaveBeenCalledTimes(1);
  expect(m.clean).toHaveBeenCalledWith("s1", ["a", "b", "c"]);
  finish({
    op: 7,
    trashedBytes: 6_549_825_126,
    unlocated: 0,
    results: [
      result("a", { status: "trashed" }),
      result("b", { status: "skipped", reason: { kind: "changed" } }),
      result("c", { status: "failed", reason: { kind: "inUse" } }),
    ],
  });
  expect(await screen.findByText("6,1 GB çöpe taşındı")).toBeInTheDocument();
  expect(screen.getByText("Yer, çöp boşaltılınca açılacak.")).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "1 öğe atlandı" })).getByText(/değişti/)).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "1 öğe taşınamadı" })).getByText(/kullanıyor/)).toBeInTheDocument();
});

test("kalıcı silme ayrı onay ister", async () => {
  const m = mockApi();
  m.clean.mockResolvedValue({ op: 7, trashedBytes: GB, unlocated: 0, results: [result("a", { status: "trashed" })] });
  const user = await scanned(m, [item({ id: "a" })]);
  await user.click(move());
  await user.click(within(dialog()).getByRole("button", { name: "Çöpe taşı" }));
  await user.click(await screen.findByRole("button", { name: "Zeyra'nın taşıdıklarını kalıcı sil" }));
  expect(m.purge).not.toHaveBeenCalled();
  expect(within(dialog()).getByText(/geri alınamaz/)).toBeInTheDocument();
  await user.click(within(dialog()).getByRole("button", { name: "Kalıcı sil" }));
  expect(m.purge).toHaveBeenCalledWith(7);
  expect(await screen.findByText("1,0 GB yer açıldı.")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Geri al" })).toBeNull();
});

test("sistem paketleri ayrı düğme ve geri alınamaz onayıyla temizlenir", async () => {
  const m = mockApi();
  const apt = item({ id: "apt", category: "systemPackageCache", safety: "review", reversible: false });
  const user = await scanned(m, [apt, item({ id: "a" })]);
  expect(screen.queryByRole("checkbox", { name: /apt/ })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Paket önbelleğini sil" }));
  expect(within(dialog()).getByText(/Bu işlem geri alınamaz/)).toBeInTheDocument();
  await user.click(within(dialog()).getByRole("button", { name: "Kalıcı sil" }));
  expect(m.cleanSystemPackages).toHaveBeenCalledWith("s1", "apt");
  await waitFor(() => expect(screen.queryByRole("button", { name: "Paket önbelleğini sil" })).toBeNull());
  expect(move()).toBeEnabled();
});

test("kota aşılınca seçim korunur ve ne yapılacağı söylenir", async () => {
  const m = mockApi();
  m.clean.mockRejectedValue({ kind: "quotaExceeded", detail: { volume: "C:\\", needed: 2, free: 1 } });
  const user = await scanned(m, [item({ id: "a" })]);
  await user.click(move());
  await user.click(within(dialog()).getByRole("button", { name: "Çöpe taşı" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Geri Dönüşüm Kutusu'nda yeterli yer yok. Seçimi azalt veya kutuyu boşalt.",
  );
  expect(box(/^a/)).toBeChecked();
});

test("tarama iptal edilebilir", async () => {
  const m = mockApi();
  const user = await open();
  await goCleanup(user);
  await user.click(screen.getByRole("button", { name: "Taramayı durdur" }));
  expect(m.cancelScan).toHaveBeenCalled();
  m.done({ error: { kind: "cancelled" } });
  expect(screen.getByRole("button", { name: "Tara" })).toBeEnabled();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("bulunacak bir şey yoksa bunu söyler", async () => {
  await scanned(mockApi(), []);
  expect(screen.getByText("Temizlenecek bir şey yok")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Çöpe taşı" })).toBeNull();
});

test("paketler silinirken çöpe taşındığı söylenmez", async () => {
  const m = mockApi();
  m.cleanSystemPackages.mockImplementation(() => new Promise(() => {}));
  const user = await scanned(m, [
    item({ id: "apt", category: "systemPackageCache", safety: "review", reversible: false }),
  ]);
  await user.click(screen.getByRole("button", { name: "Paket önbelleğini sil" }));
  await user.click(within(dialog()).getByRole("button", { name: "Kalıcı sil" }));
  expect(screen.getByText("Paket önbelleği siliniyor")).toBeInTheDocument();
  expect(screen.queryByText(/Çöpe taşınıyor/)).toBeNull();
});

test("öğelerin yolu listede görünür", async () => {
  await scanned(mockApi(), [item({ id: "a" })]);
  expect(screen.getByText("C:\\x\\a")).toBeInTheDocument();
});

test("temizlikten taşıyınca bildirim çıkar ve oradan geri alınır", async () => {
  const m = mockApi();
  m.clean.mockResolvedValue({ op: 9, trashedBytes: GB, unlocated: 0, results: [result("a", { status: "trashed" })] });
  m.restore.mockResolvedValue([{ record: 1, displayPath: "x", outcome: { kind: "restored" } }]);
  const user = await scanned(m, [item({ id: "a" })]);
  await user.click(move());
  await user.click(within(dialog()).getByRole("button", { name: "Çöpe taşı" }));
  const toast = await screen.findByRole("status", { name: "Bildirim" });
  await user.click(within(toast).getByRole("button", { name: "Taşımayı geri al" }));
  expect(m.restore).toHaveBeenCalledWith(9, "skip");
  expect(await within(toast).findByText("Geri yüklendi")).toBeInTheDocument();
});
