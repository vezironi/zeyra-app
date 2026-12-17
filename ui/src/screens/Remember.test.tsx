import { screen, within } from "@testing-library/react";
import { mockApi, openHome } from "../test-app";

afterEach(() => vi.restoreAllMocks());

const current = () => within(screen.getByRole("navigation")).getByRole("button", { current: "page" });

test("son açık ekran hatırlanır", async () => {
  localStorage.setItem("zeyra.screen", "apps");
  mockApi();
  await openHome();
  expect(current()).toHaveAccessibleName(/^Uygulamalar/);
});

test("geçersiz ekran adı Ana Sayfa'yı açar", async () => {
  localStorage.setItem("zeyra.screen", "yok");
  mockApi();
  await openHome();
  expect(current()).toHaveAccessibleName("Ana Sayfa");
});

test("ekran değişince kaydedilir", async () => {
  mockApi();
  const user = await openHome();
  await user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Geçmiş/ }));
  expect(localStorage.getItem("zeyra.screen")).toBe("history");
});

test("kurulum bitmediyse karşılama açılır", async () => {
  localStorage.setItem("zeyra.screen", "apps");
  mockApi({ onboarded: false });
  await openHome();
  expect(screen.queryByRole("navigation")).toBeNull();
});

test("karşılamadan sonra Ana Sayfa açılır, hatırlanan ekran değil", async () => {
  localStorage.setItem("zeyra.screen", "duplicates");
  mockApi({ onboarded: false });
  const user = await openHome();
  await user.click(screen.getByRole("button", { name: /Başla/ }));
  expect(await within(await screen.findByRole("navigation")).findByRole("button", { current: "page" })).toHaveAccessibleName(
    "Ana Sayfa",
  );
});
