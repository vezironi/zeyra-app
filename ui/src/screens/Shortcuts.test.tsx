import { screen, within } from "@testing-library/react";
import { mockApi, openHome } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const nav = () => within(screen.getByRole("navigation"));
const current = () => nav().getByRole("button", { current: "page" });

test("Ctrl+rakam ve Ctrl+virgül ekranlara götürür", async () => {
  mockApi();
  const user = await openHome();
  await user.keyboard("{Control>}8{/Control}");
  expect(current()).toHaveAccessibleName(/^Uygulamalar/);
  await user.keyboard("{Control>},{/Control}");
  expect(current()).toHaveAccessibleName("Ayarlar");
  await user.keyboard("{Control>}1{/Control}");
  expect(current()).toHaveAccessibleName("Ana Sayfa");
});

test("Ctrl+F sayfadaki aramaya gider", async () => {
  mockApi();
  const user = await openHome();
  await user.keyboard("{Control>}8{/Control}");
  await user.keyboard("{Control>}f{/Control}");
  expect(screen.getByRole("searchbox", { name: "Ara" })).toHaveFocus();
});

test("açık pencere varken kısayollar çalışmaz", async () => {
  const m = mockApi();
  m.apps.mockResolvedValue([{ id: "a", name: "Deneme", publisher: "", bytes: null, installed: "", kind: "desktop" }]);
  m.removalPlan.mockResolvedValue({ removes: ["Deneme"], blockedBy: null });
  const user = await openHome();
  await user.keyboard("{Control>}8{/Control}");
  await user.click(await screen.findByRole("button", { name: "Deneme kaldır" }));
  await screen.findByRole("dialog");
  await user.keyboard("{Control>}1{/Control}");
  expect(current()).toHaveAccessibleName(/^Uygulamalar/);
});

test("kenar çubuğu kısayolu ipucunda söyler", async () => {
  mockApi();
  await openHome();
  expect(nav().getByRole("button", { name: /^Uygulamalar/ })).toHaveAttribute("title", "Ctrl+8");
  expect(nav().getByRole("button", { name: "Ayarlar" })).toHaveAttribute("title", "Ctrl+,");
});

test("arama olmayan sayfada da tarayıcının bul kutusu açılmaz", async () => {
  const { fireEvent } = await import("@testing-library/react");
  mockApi();
  await openHome();
  // Olay iptal edilirse fireEvent false döner.
  expect(fireEvent.keyDown(window, { key: "f", ctrlKey: true })).toBe(false);
  expect(fireEvent.keyDown(window, { key: "g", ctrlKey: true })).toBe(false);
  expect(fireEvent.keyDown(window, { key: "G", ctrlKey: true, shiftKey: true })).toBe(false);
  expect(fireEvent.keyDown(window, { key: "F3" })).toBe(false);
});

test("karşılama ekranında da bul kutusu açılmaz", async () => {
  const { fireEvent } = await import("@testing-library/react");
  mockApi({ onboarded: false });
  await openHome();
  expect(fireEvent.keyDown(window, { key: "f", ctrlKey: true })).toBe(false);
});

test("yazdırma penceresi açılmaz, yenileme ve yakınlaştırma dokunulmaz", async () => {
  const { fireEvent } = await import("@testing-library/react");
  mockApi();
  await openHome();
  expect(fireEvent.keyDown(window, { key: "p", ctrlKey: true })).toBe(false);
  expect(fireEvent.keyDown(window, { key: "P", ctrlKey: true, shiftKey: true })).toBe(false);
  expect(fireEvent.keyDown(window, { key: "r", ctrlKey: true })).toBe(true);
  expect(fireEvent.keyDown(window, { key: "+", ctrlKey: true })).toBe(true);
});
