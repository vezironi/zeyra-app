import { act, screen, waitFor, within } from "@testing-library/react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import type { FileView } from "../bindings/FileView";
import type { MapView } from "../bindings/MapView";
import { GB, item, mockApi, open } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const MB = 1024 ** 2;
const file = (id: string, o: Partial<FileView> = {}): FileView => ({
  id,
  name: id,
  folder: "D:\\V",
  bytes: GB,
  modified: 1_700_000_000,
  kind: "videos",
  ...o,
});
const moved = (...ids: string[]): CleanReport => ({
  op: 5,
  trashedBytes: ids.length * GB,
  unlocated: 0,
  results: ids.map((id) => ({ itemId: id, displayPath: id, bytes: GB, outcome: { status: "trashed" } })),
});

function mockFiles() {
  const m = mockApi();
  let indexDone = () => {};
  let dupDone: (ok: boolean) => void = () => {};
  const off = async () => () => {};
  vi.spyOn(api, "onIndexDone").mockImplementation((f) => ((indexDone = f), off()));
  vi.spyOn(api, "onDuplicatesDone").mockImplementation((f) => ((dupDone = f), off()));
  vi.spyOn(api, "onDuplicatesProgress").mockImplementation(off);
  return {
    ...m,
    buildIndex: vi.spyOn(api, "buildIndex").mockResolvedValue(),
    largeFiles: vi.spyOn(api, "largeFiles").mockResolvedValue({ scanId: "L", files: [] }),
    findDuplicates: vi.spyOn(api, "findDuplicates").mockResolvedValue(),
    duplicates: vi.spyOn(api, "duplicates").mockResolvedValue({ scanId: "D", groups: [] }),
    mapList: vi.spyOn(api, "mapList"),
    mapPick: vi.spyOn(api, "mapPick"),
    warnings: vi.spyOn(api, "moveWarnings").mockResolvedValue([]),
    indexDone: () => act(async () => indexDone()),
    dupDone: (ok = true) => act(async () => dupDone(ok)),
  };
}
const go = async (name: string) => {
  const user = await open();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name }));
  return user;
};
const box = (name: string | RegExp) => screen.getByRole("checkbox", { name });
const dialog = () => within(screen.getByRole("dialog"));

test("büyük dosyalar: önce diskler okunur, hiçbiri seçili gelmez, eşik süzer", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv"), file("orta.mkv", { bytes: 60 * MB })] });
  const user = await go("Büyük Dosyalar");
  expect(m.buildIndex).toHaveBeenCalledTimes(1);
  expect(screen.getByText("Diskler okunuyor")).toBeInTheDocument();
  await m.indexDone();
  expect(await screen.findByRole("checkbox", { name: "film.mkv" })).not.toBeChecked();
  // Varsayılan eşik 100 MB.
  expect(screen.queryByText("orta.mkv")).toBeNull();
  await user.click(screen.getByRole("combobox", { name: "En küçük boyut" }));
  await user.click(screen.getByRole("option", { name: "50 MB" }));
  expect(box("orta.mkv")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Çöpe taşı" })).toBeDisabled();
});

test("büyük dosyalar: türe göre süzer ve süzgeç dışındaki seçim taşınmaz", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv"), file("yedek.zip", { kind: "archives" })] });
  m.clean.mockResolvedValue(moved("yedek.zip"));
  const user = await go("Büyük Dosyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
  await user.click(box("yedek.zip"));
  await user.click(screen.getByRole("combobox", { name: "Tür" }));
  await user.click(screen.getByRole("option", { name: "Arşivler" }));
  expect(screen.queryByText("film.mkv")).toBeNull();
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("dialog");
  expect(dialog().getByText("1 öğe, 1,0 GB çöpe taşınsın mı?")).toBeInTheDocument();
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  expect(m.clean).toHaveBeenCalledWith("L", ["yedek.zip"]);
  expect(await screen.findByText("1,0 GB çöpe taşındı")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Geri al" })).toBeInTheDocument();
  await waitFor(() => expect(m.largeFiles).toHaveBeenCalledTimes(2));
});

const group = (...ids: string[]) => ({ bytesEach: GB, files: ids.map((id, n) => file(id, { modified: 100 - n })) });

test("kopyalar: hiçbiri seçili gelmez ve grubun sonuncusu seçilemez", async () => {
  const m = mockFiles();
  m.duplicates.mockResolvedValue({ scanId: "D", groups: [group("a", "b")] });
  const user = await go("Kopyalar");
  await m.indexDone();
  expect(m.findDuplicates).toHaveBeenCalledTimes(1);
  await m.dupDone();
  expect(await screen.findByRole("checkbox", { name: "a" })).not.toBeChecked();
  await user.click(box("a"));
  expect(box("b")).toBeDisabled();
  await user.click(box("a"));
  expect(box("b")).toBeEnabled();
});

test("kopyalar: en eskisi kalsın toplu seçer", async () => {
  const m = mockFiles();
  m.duplicates.mockResolvedValue({ scanId: "D", groups: [group("a", "b", "c")] });
  const user = await go("Kopyalar");
  await m.indexDone();
  await m.dupDone();
  await user.click(await screen.findByRole("button", { name: "En eskisi kalsın" }));
  expect([box("a"), box("b"), box("c")].map((c) => (c as HTMLInputElement).checked)).toEqual([true, true, false]);
  await user.click(screen.getByRole("button", { name: "En yenisi kalsın" }));
  expect([box("a"), box("b"), box("c")].map((c) => (c as HTMLInputElement).checked)).toEqual([false, true, true]);
});

test("kopya araması iptal edilince yeniden başlatılabilir", async () => {
  const m = mockFiles();
  const cancel = vi.spyOn(api, "cancelDuplicates").mockResolvedValue();
  const user = await go("Kopyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("button", { name: "Durdur" }));
  expect(cancel).toHaveBeenCalled();
  await m.dupDone(false);
  await user.click(await screen.findByRole("button", { name: "Kopyaları ara" }));
  expect(m.findDuplicates).toHaveBeenCalledTimes(2);
});

const view = (over: Partial<MapView> = {}): MapView => ({
  trail: [{ id: 0, name: "C:\\" }],
  bytes: 10 * GB,
  entries: [
    { id: "1-0", dir: 4, name: "Foto", bytes: 6 * GB, kind: null, protected: false, unreadable: false },
    { id: "1-1", dir: 5, name: "Windows", bytes: 3 * GB, kind: null, protected: true, unreadable: false },
    { id: "1-2", dir: null, name: "a.zip", bytes: GB, kind: "archives", protected: false, unreadable: false },
  ],
  restCount: 0,
  restBytes: 0,
  ...over,
});

test("harita klasöre girer, yoldan geri döner ve korunanı taşıtmaz", async () => {
  const m = mockFiles();
  m.mapList.mockResolvedValue(view());
  const user = await go("Disk Haritası");
  await m.indexDone();
  const list = within(await screen.findByRole("list", { name: "İçindekiler" }));
  expect(list.queryByRole("button", { name: "Çöpe taşı: Windows" })).toBeNull();
  expect(list.getByRole("button", { name: "Çöpe taşı: a.zip" })).toBeInTheDocument();
  m.mapList.mockResolvedValue(view({ trail: [{ id: 0, name: "C:\\" }, { id: 4, name: "Foto" }], entries: [] }));
  await user.click(list.getByRole("button", { name: /^Foto/ }));
  expect(m.mapList).toHaveBeenLastCalledWith("C:\\", 4);
  const trail = within(await screen.findByRole("navigation", { name: "Konum" }));
  await user.click(trail.getByRole("button", { name: "C:" }));
  expect(m.mapList).toHaveBeenLastCalledWith("C:\\", 0);
});

test("haritadan taşıma onay ister ve listeyi yeniler", async () => {
  const m = mockFiles();
  m.mapList.mockResolvedValue(view());
  m.mapPick.mockResolvedValue({ scanId: "M", item: item({ id: "z", bytes: GB, label: "a.zip" }) });
  m.clean.mockResolvedValue(moved("z"));
  const user = await go("Disk Haritası");
  await m.indexDone();
  await user.click(await screen.findByRole("button", { name: "Çöpe taşı: a.zip" }));
  expect(m.clean).not.toHaveBeenCalled();
  expect(await screen.findByRole("dialog", { name: "a.zip, 1,0 GB çöpe taşınsın mı?" })).toBeInTheDocument();
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  expect(m.clean).toHaveBeenCalledWith("M", ["z"]);
  expect(await screen.findByText("1,0 GB çöpe taşındı")).toBeInTheDocument();
  await waitFor(() => expect(m.mapList).toHaveBeenCalledTimes(2));
});

test("genel bakıştaki disk haritayı açar", async () => {
  const m = mockFiles();
  m.mapList.mockResolvedValue(view());
  const user = await open();
  await user.click(await screen.findByRole("button", { name: "Oyunlar (D:) haritasını aç" }));
  await m.indexDone();
  await waitFor(() => expect(m.mapList).toHaveBeenCalledWith("D:\\", 0));
});

test("kopyalar: tarihler eşitse kopya adı taşıyan değil özgün ad kalır", async () => {
  const m = mockFiles();
  const same = ["Foto (1).jpg", "Foto - Kopya.jpg", "Foto.jpg"].map((n) => file(n, { modified: 5 }));
  m.duplicates.mockResolvedValue({ scanId: "D", groups: [{ bytesEach: GB, files: same }] });
  const user = await go("Kopyalar");
  await m.indexDone();
  await m.dupDone();
  for (const name of ["En eskisi kalsın", "En yenisi kalsın"]) {
    await user.click(await screen.findByRole("button", { name }));
    expect(box("Foto.jpg")).not.toBeChecked();
    expect(box("Foto (1).jpg")).toBeChecked();
    expect(box("Foto - Kopya.jpg")).toBeChecked();
  }
});

test("kopyalar: toplu seçim ekranda olmayan grupları seçmez ve sayı söylenir", async () => {
  const m = mockFiles();
  const groups = Array.from({ length: 103 }, (_, i) => group(`a${i}`, `b${i}`));
  m.duplicates.mockResolvedValue({ scanId: "D", groups });
  const user = await go("Kopyalar");
  await m.indexDone();
  await m.dupDone();
  await user.click(await screen.findByRole("button", { name: "En eskisi kalsın" }));
  expect(screen.getByText("100 öğe,")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "3 grup daha var, devamını göster" }));
  expect(box("a102")).not.toBeChecked();
});

test("taşımadan önce uyarılar onayda görünür", async () => {
  const m = mockFiles();
  m.mapList.mockResolvedValue(view());
  m.mapPick.mockResolvedValue({ scanId: "M", item: item({ id: "z", label: "Foto", displayPath: "C:\\Foto" }) });
  m.warnings.mockResolvedValue(["program", "synced", "noCopyLeft"]);
  const user = await go("Disk Haritası");
  await m.indexDone();
  await user.click(await screen.findByRole("button", { name: "Çöpe taşı: Foto" }));
  await screen.findByRole("dialog");
  expect(m.warnings).toHaveBeenCalledWith("M", ["z"]);
  expect(dialog().getByText("C:\\Foto")).toBeInTheDocument();
  expect(dialog().getByText(/çalışan bir program var/)).toBeInTheDocument();
  expect(dialog().getByText(/diğer cihazlarından da silinir/)).toBeInTheDocument();
  expect(dialog().getByText(/kopyası kalmayacak/)).toBeInTheDocument();
});

test("okunamayan klasör gizlenmez", async () => {
  const m = mockFiles();
  m.mapList.mockResolvedValue(
    view({ entries: [{ id: "1-0", dir: 4, name: "Kapalı", bytes: 0, kind: null, protected: false, unreadable: true }] }),
  );
  await go("Disk Haritası");
  await m.indexDone();
  expect(await screen.findByText("Okunamadı")).toBeInTheDocument();
});

test("geri alınca taşındı başlığı kalkar, yer açmayan taşıma da söylenir", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv")] });
  m.clean.mockResolvedValue({ ...moved("film.mkv"), trashedBytes: 0 });
  m.restore.mockResolvedValue([{ record: 1, displayPath: "x", outcome: { kind: "restored" } }]);
  const user = await go("Büyük Dosyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("dialog");
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  expect(await screen.findByText("1 öğe çöpe taşındı")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Geri al" }));
  expect(await screen.findByText("1 öğe geri alındı.")).toBeInTheDocument();
  expect(screen.queryByText("1 öğe çöpe taşındı")).toBeNull();
});

test("taşıma bildirimi çıkar; bildirimden geri alınca sayfadaki Geri al da kalkar", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv")] });
  m.clean.mockResolvedValue(moved("film.mkv"));
  m.restore.mockResolvedValue([{ record: 1, displayPath: "x", outcome: { kind: "restored" } }]);
  const user = await go("Büyük Dosyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("dialog");
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  const toast = await screen.findByRole("status", { name: "Bildirim" });
  expect(toast).toHaveTextContent("Çöpe taşındı");
  await user.click(within(toast).getByRole("button", { name: "Taşımayı geri al" }));
  expect(m.restore).toHaveBeenCalledWith(5, "skip");
  await waitFor(() => expect(screen.queryByRole("button", { name: "Geri al" })).toBeNull());
});

test("diskler okunurken ilerleme görünür", async () => {
  const m = mockFiles();
  await go("Disk Haritası");
  expect(screen.queryByRole("progressbar", { name: "Okunan" })).toBeNull();
  await m.usage({ mount: "C:\\", finished: false, measuredAt: 0, files: 128_400, parts: [{ kind: "apps", bytes: 212 * GB }] });
  const bar = screen.getByRole("progressbar", { name: "Okunan" });
  expect(bar).toHaveAttribute("aria-valuenow", "39");
  expect(screen.getByText("128.400 dosya · 212,0 GB okundu")).toBeInTheDocument();
});

test("sayfadan geri alınınca bildirimdeki Geri al da kalkar", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv")] });
  m.clean.mockResolvedValue(moved("film.mkv"));
  m.restore.mockResolvedValue([{ record: 1, displayPath: "x", outcome: { kind: "restored" } }]);
  const user = await go("Büyük Dosyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("dialog");
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("status", { name: "Bildirim" });
  await user.click(screen.getByRole("button", { name: "Geri al" }));
  await waitFor(() => expect(screen.queryByRole("status", { name: "Bildirim" })).toBeNull());
  expect(m.restore).toHaveBeenCalledTimes(1);
});

test("bildirimden geri alma tam olmazsa sayfadaki Geri al kalır", async () => {
  const m = mockFiles();
  m.largeFiles.mockResolvedValue({ scanId: "L", files: [file("film.mkv")] });
  m.clean.mockResolvedValue(moved("film.mkv"));
  m.restore.mockResolvedValue([{ record: 1, displayPath: "x", outcome: { kind: "collision" } }]);
  m.listHistory.mockResolvedValue([
    { id: 5, startedAt: 1, finishedAt: 1, records: [{ state: "trashed" }] } as never,
  ]);
  const user = await go("Büyük Dosyalar");
  await m.indexDone();
  await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  await screen.findByRole("dialog");
  await user.click(dialog().getByRole("button", { name: "Çöpe taşı" }));
  const toast = await screen.findByRole("status", { name: "Bildirim" });
  await user.click(within(toast).getByRole("button", { name: "Taşımayı geri al" }));
  expect(await within(toast).findByText("Bir kısmı geri yüklenemedi")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Geri al" })).toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "1,0 GB çöpe taşındı" })).toBeInTheDocument();
});

describe("disk ayrımı", () => {
  const onC = (id: string, o: Partial<FileView> = {}) => file(id, { folder: "C:\\Users\\ben\\V", ...o });
  const onD = (id: string, o: Partial<FileView> = {}) => file(id, { folder: "D:\\Yedek", ...o });
  const pick = async (user: Awaited<ReturnType<typeof go>>, name: string) => {
    await user.click(screen.getByRole("combobox", { name: "Disk" }));
    await user.click(screen.getByRole("option", { name }));
  };

  test("büyük dosyalar tüm disklerde diske göre bölünür ve süzülür", async () => {
    const m = mockFiles();
    m.largeFiles.mockResolvedValue({ scanId: "L", files: [onC("film.mkv"), onD("yedek.zip", { bytes: 3 * GB })] });
    const user = await go("Büyük Dosyalar");
    await m.indexDone();
    const d = await screen.findByRole("region", { name: "Oyunlar (D:)" });
    expect(within(d).getByRole("heading")).toHaveTextContent("Oyunlar (D:) · 1 dosya · 3,0 GB");
    expect(within(d).getByRole("checkbox", { name: "yedek.zip" })).toBeInTheDocument();
    expect(within(screen.getByRole("region", { name: "C:" })).getByRole("checkbox", { name: "film.mkv" })).toBeInTheDocument();
    await pick(user, "Oyunlar (D:)");
    expect(screen.queryByRole("checkbox", { name: "film.mkv" })).toBeNull();
    expect(box("yedek.zip")).toBeInTheDocument();
  });

  test("ana disk dışındaki dosyalar onayda ayrıca söylenir", async () => {
    const m = mockFiles();
    m.largeFiles.mockResolvedValue({ scanId: "L", files: [onC("film.mkv"), onD("yedek.zip")] });
    const user = await go("Büyük Dosyalar");
    await m.indexDone();
    await user.click(await screen.findByRole("checkbox", { name: "film.mkv" }));
    await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
    expect(within(await screen.findByRole("dialog")).queryByText(/diskinde/)).toBeNull();
    await user.click(dialog().getByRole("button", { name: "Vazgeç" }));
    await user.click(box("yedek.zip"));
    await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
    expect(within(await screen.findByRole("dialog")).getByText("1 dosya Oyunlar (D:) diskinde.")).toBeInTheDocument();
  });

  test("kopyalar diske göre süzülür; öbür diskteki kopya seçilemez, toplu seçim yalnızca o diskte", async () => {
    const m = mockFiles();
    const spread = { bytesEach: GB, files: [onC("a", { modified: 100 }), onD("b", { modified: 99 }), onD("c", { modified: 98 })] };
    const local = { bytesEach: GB, files: [onC("x", { modified: 5 }), onC("y", { modified: 4 })] };
    m.duplicates.mockResolvedValue({ scanId: "D", groups: [spread, local] });
    const user = await go("Kopyalar");
    await m.indexDone();
    await m.dupDone();
    // Disklere yayılan grupta her satır diskini söyler.
    const row = (await screen.findByRole("checkbox", { name: "b" })).closest("li")!;
    expect(row).toHaveTextContent("Oyunlar (D:)");
    await pick(user, "Oyunlar (D:)");
    expect(screen.queryByRole("checkbox", { name: "x" })).toBeNull();
    expect(box("a")).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "En eskisi kalsın" }));
    expect([box("a"), box("b"), box("c")].map((c) => (c as HTMLInputElement).checked)).toEqual([false, true, false]);
  });
});
