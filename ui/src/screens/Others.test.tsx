import { screen, waitFor, within } from "@testing-library/react";
import type { OperationView } from "../bindings/OperationView";
import type { RecordState } from "../bindings/RecordState";
import type { RestoreResult } from "../bindings/RestoreResult";
import { resolveLang } from "../i18n";
import { GB, goCleanup, item, mockApi, open, scanned, settings } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const op = (id: number, ...states: RecordState[]): OperationView => ({
  id,
  startedAt: 1_797_500_000,
  records: states.map((state, n) => ({
    id: id * 10 + n,
    displayPath: `C:\\x\\${id}-${n}`,
    bytes: GB,
    category: "temp",
    state,
    reason: null,
  })),
});
const restored = (...kinds: RestoreResult["outcome"][]): RestoreResult[] =>
  kinds.map((outcome, record) => ({ record, displayPath: "x", outcome }));
const go = async (name: string) => {
  const user = await open();
  await user.click(screen.getByRole("button", { name }));
  return user;
};

test("geçmiş boyutu ve sonucu gösterir, Geri al yalnızca çöpteki için var", async () => {
  mockApi().listHistory.mockResolvedValue([op(2, "trashed", "skipped"), op(1, "restored")]);
  await go("Geçmiş");
  const rows = await screen.findAllByRole("article");
  expect(rows).toHaveLength(2);
  // Atlanan öğe taşınmış sayılmaz.
  expect(within(rows[0]!).getByText("1 öğe, 1,0 GB")).toBeInTheDocument();
  expect(within(rows[0]!).getByText(/2026/)).toBeInTheDocument();
  expect(within(rows[0]!).getByText("Çöpte")).toBeInTheDocument();
  expect(within(rows[0]!).getByRole("button", { name: "Geri al" })).toBeInTheDocument();
  expect(within(rows[1]!).queryByRole("button", { name: "Geri al" })).toBeNull();
});

test("ad çakışınca sorar ve kopya olarak geri alır", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([op(3, "trashed")]);
  m.restore.mockResolvedValueOnce(restored({ kind: "collision" })).mockResolvedValueOnce(restored({ kind: "restored" }));
  const user = await go("Geçmiş");
  await user.click(await screen.findByRole("button", { name: "Geri al" }));
  expect(m.restore).toHaveBeenLastCalledWith(3, "skip", "tr");
  const dialog = await screen.findByRole("dialog", { name: "Burada aynı adlı bir dosya var" });
  expect(within(dialog).getByRole("button", { name: "Atla" })).toBeInTheDocument();
  await user.click(within(dialog).getByRole("button", { name: "Kopya olarak geri al" }));
  expect(m.restore).toHaveBeenLastCalledWith(3, "restoreAsCopy", "tr");
  expect(await screen.findByText("1 öğe geri alındı.")).toBeInTheDocument();
});

test("çöpte olmayan öğeyi söyler", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([op(3, "trashed")]);
  m.restore.mockResolvedValue(restored({ kind: "gone" }));
  const user = await go("Geçmiş");
  await user.click(await screen.findByRole("button", { name: "Geri al" }));
  expect(await screen.findByText("Öğe artık çöpte değil.")).toBeInTheDocument();
});

test("ayarlar hemen kaydedilir ve dil anında değişir", async () => {
  const m = mockApi();
  const user = await go("Ayarlar");
  await user.click(
    within(screen.getByRole("region", { name: "Dokunulmayacak klasörler" })).getByRole("button", { name: "Klasör ekle" }),
  );
  await waitFor(() => expect(m.saveSettings).toHaveBeenLastCalledWith({ ...settings, excluded: ["C:\\kod"] }));
  await user.click(await screen.findByRole("button", { name: "C:\\kod klasörünü listeden çıkar" }));
  await waitFor(() => expect(m.saveSettings).toHaveBeenLastCalledWith(settings));
  await user.click(screen.getByRole("combobox", { name: "Dil" }));
  await user.click(screen.getByRole("option", { name: "English" }));
  expect(await screen.findByRole("button", { name: /^Cleanup/ })).toBeInTheDocument();
  await user.click(screen.getByRole("radio", { name: "Dark" }));
  await waitFor(() => expect(document.documentElement.dataset.theme).toBe("dark"));
});

test("kaydedilemeyen ayar geri alınır ve söylenir", async () => {
  const m = mockApi();
  m.saveSettings.mockRejectedValue({ kind: "io", detail: "disk dolu" });
  const user = await go("Ayarlar");
  await user.click(screen.getByRole("radio", { name: "Koyu" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("disk dolu");
  expect(screen.getByRole("radio", { name: "Sistemle aynı" })).toBeChecked();
});

test("tarama sonucu ekran değişince kaybolmaz", async () => {
  const user = await scanned(mockApi(), [item({ id: "a" })]);
  await user.click(screen.getByRole("button", { name: "Ayarlar" }));
  await goCleanup(user);
  expect(screen.getByText("1,0 GB yer açılabilir")).toBeVisible();
});

test("dil sistemden seçilir", () => {
  expect(resolveLang(null, "tr-TR")).toBe("tr");
  expect(resolveLang(null, "de-DE")).toBe("en");
  expect(resolveLang("tr", "en-US")).toBe("tr");
});

test("karşılama yalnızca ilk açılışta görünür", async () => {
  const m = mockApi({ onboarded: false });
  const user = await open();
  expect(screen.queryByRole("navigation")).toBeNull();
  await user.click(screen.getByRole("button", { name: "Başla" }));
  expect(m.saveSettings).toHaveBeenCalledWith(settings);
  expect(await screen.findByRole("navigation")).toBeInTheDocument();
});

test("sıfırlanan ayarlar her ekranda bildirilir", async () => {
  mockApi({}, true);
  await open();
  expect(screen.getByRole("alert")).toHaveTextContent("Dokunulmayacak klasörlerini yeniden ekle.");
});

test("sıfırlama uyarısı karşılamada da görünür ve Başla ile kaybolmaz", async () => {
  mockApi({ onboarded: false }, true);
  const user = await open();
  expect(screen.getByRole("alert")).toHaveTextContent("Dokunulmayacak klasörlerini yeniden ekle.");
  await user.click(screen.getByRole("button", { name: "Başla" }));
  expect(await screen.findByRole("navigation")).toBeInTheDocument();
  expect(screen.getByRole("alert")).toHaveTextContent("Dokunulmayacak klasörlerini yeniden ekle.");
  await user.click(screen.getByRole("button", { name: "Anladım" }));
  expect(screen.queryByRole("alert")).toBeNull();
});

test("adı verilemeyen dosyanın yeri gösterilir", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([op(3, "trashed")]);
  m.restore.mockResolvedValue(
    restored({ kind: "stranded", detail: "C:\\x\\.zeyra-1" }, { kind: "failed", detail: "disk dolu" }),
  );
  const user = await go("Geçmiş");
  await user.click(await screen.findByRole("button", { name: "Geri al" }));
  expect(await screen.findByText(/C:\\x\\\.zeyra-1/)).toBeInTheDocument();
  expect(screen.getByText(/disk dolu/)).toBeInTheDocument();
});

test("tarayıcı açıksa verisinin neden geri gelmediği söylenir", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([op(3, "trashed")]);
  m.restore.mockResolvedValue(restored({ kind: "browserOpen", detail: "Firefox" }, { kind: "browserOpen", detail: "Firefox" }));
  const user = await go("Geçmiş");
  await user.click(await screen.findByRole("button", { name: "Geri al" }));
  expect(await screen.findByText("Önce Firefox'u kapat, sonra yeniden geri al.")).toBeInTheDocument();
});

test("çakışma penceresi dosyaları adıyla söyler; ilk turun sonucu kaybolmaz", async () => {
  const m = mockApi();
  m.listHistory.mockResolvedValue([op(3, "trashed", "trashed")]);
  m.restore
    .mockResolvedValueOnce([
      { record: 30, displayPath: "C:\\x\\a.txt", outcome: { kind: "restored" } },
      { record: 31, displayPath: "C:\\x\\rapor.docx", outcome: { kind: "collision" } },
    ])
    .mockResolvedValueOnce([{ record: 31, displayPath: "C:\\x\\rapor.docx", outcome: { kind: "restored" } }]);
  const user = await go("Geçmiş");
  await user.click(await screen.findByRole("button", { name: "Geri al" }));
  const dialog = await screen.findByRole("dialog", { name: "Burada aynı adlı bir dosya var" });
  expect(within(dialog).getByText("C:\\x\\rapor.docx")).toBeInTheDocument();
  await user.click(within(dialog).getByRole("button", { name: "Kopya olarak geri al" }));
  expect(await screen.findByText("2 öğe geri alındı.")).toBeInTheDocument();
});

test("geçmiş, atlanan öğenin nedenini söyler", async () => {
  const m = mockApi();
  const o = op(4, "trashed", "skipped");
  o.records[1]!.reason = JSON.stringify({ kind: "inUse" });
  m.listHistory.mockResolvedValue([o]);
  const user = await go("Geçmiş");
  await user.click(await screen.findByText("Öğeler"));
  expect(screen.getByText(/Atlandı, 1,0 GB · .*kullanıyor/)).toBeInTheDocument();
});
