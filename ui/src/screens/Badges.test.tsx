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
