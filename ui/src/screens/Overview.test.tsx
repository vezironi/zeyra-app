import { screen, within } from "@testing-library/react";
import { GB, item, mockApi, open } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const ready = async (m = mockApi()) => {
  const user = await open();
  m.event({ kind: "item", detail: item({ id: "npm", category: "packageCache", bytes: 4 * GB }) });
  m.event({ kind: "item", detail: item({ id: "pip", category: "packageCache" }) });
  m.event({ kind: "item", detail: item({ id: "eski", category: "temp", safety: "review" }) });
  m.done({ scanId: "s1" });
  return user;
};

test("açılışta kendiliğinden bir kez tarar ve sonucu özetler", async () => {
  const m = mockApi();
  await ready(m);
  expect(m.startScan).toHaveBeenCalledTimes(1);
  expect(screen.getByText("6,0 GB yer açılabilir")).toBeInTheDocument();
  const packages = screen.getByRole("button", { name: /^Paket önbellekleri/ });
  expect(within(packages).getByText("5,0 GB")).toBeInTheDocument();
  expect(within(packages).getByText("Güvenli, 2 öğe")).toBeInTheDocument();
});

test("bütün diskleri gösterir ve açılabilir yeri kendi diskine yazar", async () => {
  const m = mockApi();
  await open();
  m.event({ kind: "item", detail: item({ id: "npm", category: "packageCache" }) });
  m.event({ kind: "item", detail: item({ id: "p", displayPath: "d:\\kod\\p\\node_modules", bytes: 3 * GB }) });
  m.done({ scanId: "s1" });
  const c = within(await screen.findByRole("listitem", { name: "C:" }));
  const d = within(screen.getByRole("listitem", { name: "Oyunlar (D:)" }));
  expect(c.getByText("200,0 GB")).toBeInTheDocument();
  expect(c.getByText("boş, toplam 500,0 GB")).toBeInTheDocument();
  expect(c.getByText("1,0 GB açılabilir")).toBeInTheDocument();
  expect(d.getByText("750,0 GB")).toBeInTheDocument();
  expect(d.getByText("3,0 GB açılabilir")).toBeInTheDocument();
});

test("disk okunamazsa sayı uydurmaz", async () => {
  const m = mockApi();
  m.disks.mockResolvedValue([]);
  await ready(m);
  expect(screen.getByText("Disk bilgisi okunamadı.")).toBeInTheDocument();
});

test("kart Temizlik ekranını açar", async () => {
  const user = await ready();
  await user.click(screen.getByRole("button", { name: /^Geçici dosyalar/ }));
  expect(screen.getByRole("checkbox", { name: /^eski/ })).toBeInTheDocument();
});

test("genel bakıştan hiçbir şey taşınamaz", async () => {
  await ready();
  expect(screen.queryByRole("button", { name: "Çöpe taşı" })).toBeNull();
  expect(screen.getByRole("button", { name: "İncele ve seç" })).toBeEnabled();
});

test("karşılama ekranındayken tarama başlamaz", async () => {
  const m = mockApi({ onboarded: false });
  const user = await open();
  expect(m.startScan).not.toHaveBeenCalled();
  await user.click(screen.getByRole("button", { name: "Başla" }));
  expect(m.startScan).toHaveBeenCalledTimes(1);
});

test("disk doluluğunu türlere böler", async () => {
  const m = mockApi();
  m.cachedUsage.mockResolvedValue([
    {
      mount: "C:\\",
      finished: true,
      measuredAt: 1,
      files: 0,
      parts: [
        { kind: "system", bytes: 40 * GB },
        { kind: "videos", bytes: 200 * GB },
        { kind: "music", bytes: 2 * GB },
        { kind: "unmeasured", bytes: 58 * GB },
      ],
    },
  ]);
  await ready(m);
  expect(m.measureDisks).toHaveBeenCalledWith(false);
  const c = within(await screen.findByRole("listitem", { name: "C:" }));
  const names = c.getAllByRole("term").map((e) => e.textContent);
  // Büyükten küçüğe; kırıntılar Diğer'de toplanır, ölçülemeyen en sonda.
  expect(names).toEqual(["Videolar", "Sistem", "Diğer", "Okunamayan"]);
  expect(c.getByText("2,0 GB", { selector: "dd" })).toBeInTheDocument();
  expect(c.getByText("200,0 GB", { selector: "dd" })).toBeInTheDocument();
});

test("ölçüm sürerken bunu söyler ve canlı güncellenir", async () => {
  const m = mockApi();
  await ready(m);
  const d = within(await screen.findByRole("listitem", { name: "Oyunlar (D:)" }));
  m.usage({ mount: "D:\\", finished: false, measuredAt: 0, files: 0, parts: [{ kind: "apps", bytes: 90 * GB }] });
  expect(d.getByText("Uygulamalar")).toBeInTheDocument();
  expect(d.getByText("Ölçülüyor")).toBeInTheDocument();
  m.usage({ mount: "D:\\", finished: true, measuredAt: 1, files: 0, parts: [{ kind: "apps", bytes: 250 * GB }] });
  expect(d.queryByText("Ölçülüyor")).toBeNull();
});

test("disk türünün üstüne gelince ipucu balonu çıkar", async () => {
  const { fireEvent } = await import("@testing-library/react");
  const m = mockApi();
  const user = await open();
  m.usage({ mount: "C:\\", finished: true, measuredAt: 1, files: 0, parts: [{ kind: "apps", bytes: 150 * GB }, { kind: "videos", bytes: 100 * GB }] });
  const c = within(await screen.findByRole("listitem", { name: "C:" }));
  const segment = c.getByTestId("segment-apps");
  fireEvent.mouseEnter(segment);
  const tip = c.getByRole("tooltip");
  expect(tip).toHaveTextContent("Uygulamalar");
  expect(tip).toHaveTextContent("150,0 GB");
  expect(tip).toHaveTextContent("%30");
  fireEvent.mouseLeave(segment);
  expect(c.queryByRole("tooltip")).toBeNull();
  // Açıklamadaki türün üstüne gelmek de aynı balonu açar.
  await user.hover(c.getByText("Videolar"));
  expect(c.getByRole("tooltip")).toHaveTextContent("Videolar");
});
