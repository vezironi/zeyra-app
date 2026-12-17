import { screen, waitFor, within } from "@testing-library/react";
import { item, mockApi, open, openHome } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const navButton = (name: RegExp) => within(screen.getByRole("navigation")).getByRole("button", { name });
const leftover = (id: string) => item({ id, category: "leftover", safety: "review" });

test("kalıntı sayısı Uygulamalar'da görünür", async () => {
  const m = mockApi();
  m.leftovers.mockResolvedValue({ scanId: "K", items: [leftover("a"), leftover("b"), leftover("c")] });
  await openHome();
  await waitFor(() => expect(within(navButton(/^Uygulamalar/)).getByText("3")).toBeInTheDocument());
});

test("güvenlikte sorun varsa Koruma'da nokta görünür", async () => {
  const m = mockApi();
  m.security.mockResolvedValue({
    readable: true,
    canOpen: true,
    items: [{ check: { kind: "firewall", profile: "Public", on: false }, level: "problem" }],
  });
  await openHome();
  expect(await within(navButton(/^Koruma ve Gizlilik/)).findByRole("img", { name: "sorun var" })).toBeInTheDocument();
  expect(m.security).toHaveBeenCalledTimes(1);
});

test("rozet yoksa hiçbir şey eklenmez", async () => {
  mockApi();
  await openHome();
  await waitFor(() => expect(navButton(/^Uygulamalar/)).toHaveAccessibleName("Uygulamalar"));
  expect(within(navButton(/^Koruma ve Gizlilik/)).queryByRole("img")).toBeNull();
});

test("Uygulamalar'da kalıntı kalmayınca rozet kalkar", async () => {
  const m = mockApi();
  m.leftovers.mockResolvedValueOnce({ scanId: "K", items: [leftover("a")] }).mockResolvedValue({ scanId: "K", items: [] });
  const user = await open();
  await waitFor(() => expect(within(navButton(/^Uygulamalar/)).getByText("1")).toBeInTheDocument());
  await user.click(navButton(/^Uygulamalar/));
  await waitFor(() => expect(navButton(/^Uygulamalar/)).toHaveAccessibleName("Uygulamalar"));
});

test("kenar çubuğundaki Temizlik boyutu tarayıcı yüzünden taşınamayanları saymaz", async () => {
  const { GB, scanned } = await import("../test-app");
  const m = mockApi();
  await scanned(m, [
    item({ id: "a", category: "packageCache", bytes: GB }),
    item({ id: "c", category: "browserCache", bytes: GB, blockedBy: "chrome" }),
  ]);
  expect(within(navButton(/^Temizlik/)).getByText("1,0 GB")).toBeInTheDocument();
});

test("Uygulamalar'da kalıntı listesi yenilenince bakım özeti de yenilenir", async () => {
  const m = mockApi();
  const user = await open();
  m.careSummary.mockClear();
  await user.click(navButton(/^Uygulamalar/));
  await waitFor(() => expect(m.careSummary).toHaveBeenCalled());
});

test("açılışta tarama kapalıysa kalıntılar açılışta aranmaz", async () => {
  const m = mockApi({ scanOnStart: false });
  await openHome();
  await new Promise((r) => setTimeout(r, 100));
  expect(m.leftovers).not.toHaveBeenCalled();
});
