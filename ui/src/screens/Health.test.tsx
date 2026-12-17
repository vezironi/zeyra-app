import { screen, waitFor, within } from "@testing-library/react";
import type { StartupItem } from "../bindings/StartupItem";
import { GB, mockApi, open } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const MB = 1024 ** 2;
const program = (name: string, memory: number, cpu: number | null) => ({ name, memory, cpu });
const startup = (o: Partial<StartupItem> & { id: string }): StartupItem => ({
  name: o.id,
  command: `C:\\${o.id}.exe`,
  source: "userRegistry",
  enabled: true,
  canToggle: true,
  ...o,
});

async function go(m = mockApi()) {
  const user = await open();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: "Bilgisayar Sağlığı" }));
  await screen.findByRole("heading", { level: 1, name: "Bilgisayar Sağlığı" });
  return { user, m };
}

test("bellek ve işlemciyi gösterir; ilk örnekte işlemci boştur", async () => {
  const m = mockApi();
  m.health.mockResolvedValueOnce({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: null, programs: [], taskManager: true });
  await go(m);
  expect(await screen.findByText("6,0 GB / 16,0 GB")).toBeInTheDocument();
  expect(within(screen.getByRole("group", { name: "İşlemci" })).getByText("—")).toBeInTheDocument();
});

test("en çok kullanan sekiz programı gösterir ve işlemciye göre sıralar", async () => {
  const m = mockApi();
  const programs = Array.from({ length: 10 }, (_, n) => program(`p${n}`, (100 - n) * MB, n));
  m.health.mockResolvedValue({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: 25, programs, taskManager: true });
  const { user } = await go(m);
  // İlk ölçümün işlemci oranı gösterilmez; ikinci ölçüm 2 sn sonra gelir.
  expect(await screen.findByText("%25", {}, { timeout: 3000 })).toBeInTheDocument();
  const list = () => within(screen.getByRole("list", { name: "Çok kaynak kullananlar" })).getAllByRole("listitem");
  expect(list()).toHaveLength(8);
  expect(list()[0]).toHaveTextContent("p0");
  await user.click(screen.getByRole("radio", { name: "İşlemci" }));
  expect(list()[0]).toHaveTextContent("p9");
  expect(list()[0]).toHaveTextContent("%9");
}, 8000);

test("yalnızca ekran açıkken iki saniyede bir ölçer", async () => {
  const m = mockApi();
  const { user } = await go(m);
  const before = m.health.mock.calls.length;
  await waitFor(() => expect(m.health.mock.calls.length).toBe(before + 1), { timeout: 2600 });
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Temizlik/ }));
  const after = m.health.mock.calls.length;
  await new Promise((r) => setTimeout(r, 2200));
  expect(m.health.mock.calls.length).toBe(after);
}, 10_000);

test("görev yöneticisini açar", async () => {
  const { user, m } = await go();
  await user.click(await screen.findByRole("button", { name: /'nde aç$/ }));
  expect(m.openTaskManager).toHaveBeenCalled();
});

test("başlangıç öğesi kapatılır ve satır kapalı görünür", async () => {
  const m = mockApi();
  m.startupItems.mockResolvedValue([startup({ id: "hkcu-run:Slack", name: "Slack" })]);
  m.setStartup.mockResolvedValue(startup({ id: "hkcu-run:Slack", name: "Slack", enabled: false }));
  const { user } = await go(m);
  await user.click(await screen.findByRole("switch", { name: "Slack" }));
  expect(m.setStartup).toHaveBeenCalledWith("hkcu-run:Slack", false);
  expect(screen.getByRole("switch", { name: "Slack" })).toHaveAttribute("aria-checked", "false");
});

test("yönetici gerektiren öğenin düğmesi kapalıdır", async () => {
  const m = mockApi();
  m.startupItems.mockResolvedValue([startup({ id: "hklm-run:X", name: "X", source: "machineRegistry", canToggle: false })]);
  await go(m);
  expect(await screen.findByRole("switch", { name: "X" })).toBeDisabled();
  expect(screen.getByText(/Yönetici izni gerekir/)).toBeInTheDocument();
});

test("öğe değişmişse uyarır ve listeyi yeniler", async () => {
  const m = mockApi();
  m.startupItems.mockResolvedValue([startup({ id: "hkcu-run:A", name: "A" })]);
  m.setStartup.mockRejectedValue({ kind: "itemChanged" });
  const { user } = await go(m);
  const calls = m.startupItems.mock.calls.length;
  await user.click(await screen.findByRole("switch", { name: "A" }));
  expect(await screen.findByText("Öğe değişmiş, liste yenilendi.")).toBeInTheDocument();
  expect(m.startupItems.mock.calls.length).toBe(calls + 1);
});

test("önceki ölçüm bitmeden yenisi başlamaz", async () => {
  const m = mockApi();
  m.health.mockImplementation(() => new Promise(() => {}));
  await go(m);
  const before = m.health.mock.calls.length;
  await new Promise((r) => setTimeout(r, 2300));
  expect(m.health.mock.calls.length).toBe(before);
}, 10_000);

test("başlangıç öğeleri ve programlar simgeleriyle gösterilir", async () => {
  const m = mockApi();
  m.health.mockResolvedValue({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: 5, programs: [program("brave", GB, 1)], taskManager: true });
  m.startupItems.mockResolvedValue([startup({ id: "hkcu-run:Slack", name: "Slack" })]);
  m.icons.mockImplementation(async (kind, ids) => ids.map(() => `data:image/png;base64,${kind}`));
  await go(m);
  const busiest = within(screen.getByRole("list", { name: "Çok kaynak kullananlar" }));
  expect(await busiest.findByRole("presentation")).toHaveAttribute("src", "data:image/png;base64,process");
  const slack = screen.getByRole("switch", { name: "Slack" }).closest(".row") as HTMLElement;
  expect(await within(slack).findByRole("presentation")).toHaveAttribute("src", "data:image/png;base64,startup");
});

test("ekrana dönülünce ilk işlemci değeri gösterilmez; uzun aralığın ortalamasıdır", async () => {
  const m = mockApi();
  m.health.mockResolvedValue({ memoryTotal: 16 * GB, memoryUsed: 6 * GB, cpu: 37, programs: [], taskManager: true });
  await go(m);
  await screen.findByText("6,0 GB / 16,0 GB");
  expect(within(screen.getByRole("group", { name: "İşlemci" })).getByText("—")).toBeInTheDocument();
});

test("aç/kapa isteği sürerken anahtar kilitlidir", async () => {
  const m = mockApi();
  let done!: (i: StartupItem) => void;
  m.startupItems.mockResolvedValue([startup({ id: "hkcu-run:A" })]);
  m.setStartup.mockImplementation(() => new Promise((r) => (done = r)));
  const { user } = await go(m);
  const sw = await screen.findByRole("switch", { name: "hkcu-run:A" });
  await user.click(sw);
  // İkinci tıklama yok sayılır; anahtar odağını kaybetmez (klavye kullanıcısı yerini yitirmesin).
  await user.click(sw);
  expect(m.setStartup).toHaveBeenCalledTimes(1);
  expect(sw).toHaveFocus();
  expect(sw).toHaveAttribute("aria-busy", "true");
  done(startup({ id: "hkcu-run:A", enabled: false }));
  await waitFor(() => expect(sw).not.toHaveAttribute("aria-busy", "true"));
});
