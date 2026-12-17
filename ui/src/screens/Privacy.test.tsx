import { screen, within } from "@testing-library/react";
import type { ItemView } from "../bindings/ItemView";
import { item, mockApi, open } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const trace = (id: string, o: Partial<ItemView>): ItemView =>
  item({ id, label: "Chrome, Default", category: "browserHistory", safety: "review", bytes: 1024 ** 2, ...o });
const ITEMS = [
  trace("h1", { displayPath: "C:\\Chrome\\Default\\History" }),
  trace("h2", { displayPath: "C:\\Chrome\\Default\\History-journal" }),
  trace("c1", { category: "browserCookies", displayPath: "C:\\Chrome\\Default\\Network\\Cookies" }),
  trace("f1", { label: "Firefox, abc", category: "browserCookies", displayPath: "C:\\ff\\cookies.sqlite", blockedBy: "Firefox" }),
];

async function go(m = mockApi()) {
  m.privacyScan.mockResolvedValue({ scanId: "P", items: ITEMS });
  const user = await open();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Koruma ve Gizlilik/ }));
  await screen.findByRole("heading", { level: 1, name: "Koruma ve Gizlilik" });
  return { user, m };
}

test("güvenlik satırlarını seviyeleriyle gösterir", async () => {
  const m = mockApi();
  m.security.mockResolvedValue({
    readable: true,
    canOpen: true,
    items: [
      { check: { kind: "realTime", on: true }, level: "good" },
      { check: { kind: "definitions", days: 9 }, level: "warning" },
      { check: { kind: "firewall", profile: "Public", on: false }, level: "problem" },
    ],
  });
  const { user } = await go(m);
  const box = within(await screen.findByRole("list", { name: "Güvenlik" }));
  expect(box.getByText("9 gün önce")).toBeInTheDocument();
  expect(box.getByText("Güvenlik duvarı (Ortak)").closest("li")).toHaveAttribute("data-level", "problem");
  await user.click(screen.getByRole("button", { name: "Windows Güvenlik'i aç" }));
  expect(m.openSecurity).toHaveBeenCalled();
});

test("güvenlik okunamazsa değer uydurmaz", async () => {
  const m = mockApi();
  m.security.mockResolvedValue({ readable: false, canOpen: true, items: [] });
  await go(m);
  expect(await screen.findByText("Güvenlik durumu okunamadı.")).toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Güvenlik" })).toBeNull();
});

test("profil ve türe göre birleştirir, hiçbiri seçili gelmez", async () => {
  await go();
  const history = await screen.findByRole("checkbox", { name: /Chrome, Default.*Geçmiş/ });
  expect(history).not.toBeChecked();
  expect(screen.getAllByRole("checkbox")).toHaveLength(3);
  expect(within(history.closest("li")!).getByText("2,0 MB")).toBeInTheDocument();
});

test("açık tarayıcının satırı seçilemez", async () => {
  await go();
  expect(await screen.findByRole("checkbox", { name: /Firefox, abc/ })).toBeDisabled();
  expect(screen.getByText("Önce Firefox'u kapat, sonra yeniden tara.")).toBeInTheDocument();
});

test("çerez uyarısı yalnızca çerez seçiliyken çıkar ve doğru kimlikler taşınır", async () => {
  const { user, m } = await go();
  m.clean.mockResolvedValue({ op: 1, trashedBytes: 1, unlocated: 0, results: [] });
  await user.click(await screen.findByRole("checkbox", { name: /Geçmiş/ }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  let d = within(await screen.findByRole("dialog"));
  expect(d.queryByText("Bütün sitelerden çıkış yapılır.")).toBeNull();
  await user.click(d.getByRole("button", { name: "Vazgeç" }));
  await user.click(screen.getByRole("checkbox", { name: /Chrome, Default.*Çerezler/ }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  d = within(await screen.findByRole("dialog"));
  expect(d.getByText("Bütün sitelerden çıkış yapılır.")).toBeInTheDocument();
  await user.click(d.getByRole("button", { name: "Çöpe taşı" }));
  expect(m.clean).toHaveBeenCalledWith("P", ["h1", "h2", "c1"]);
});

test("onay başlığı ekrandaki satırları sayar", async () => {
  const { user } = await go();
  await user.click(screen.getByRole("checkbox", { name: /Chrome, Default.*Geçmiş/ }));
  await user.click(screen.getByRole("button", { name: "Çöpe taşı" }));
  expect(within(await screen.findByRole("dialog")).getByRole("heading")).toHaveTextContent(/^1 öğe/);
});

test("tarama başarısızsa söylenir", async () => {
  const m = mockApi();
  m.privacyScan.mockRejectedValue({ kind: "io", detail: "x" });
  const user = await open();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Koruma ve Gizlilik/ }));
  expect(await screen.findByText("Tarayıcı izleri okunamadı.")).toBeInTheDocument();
});
