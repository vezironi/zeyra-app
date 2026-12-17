import { act, screen, waitFor, within } from "@testing-library/react";
import { mockApi, openHome, settings } from "../test-app";
import * as updater from "../updater";

vi.mock("../updater", () => ({
  COFFEE_URL: "https://buymeacoffee.com/vezironidev",
  RELEASES_URL: "https://github.com/vezironi/zeyra-app/releases/latest",
  appVersion: vi.fn(async () => "0.1.0"),
  findUpdate: vi.fn(async () => null),
  openLink: vi.fn(async () => {}),
}));
const u = vi.mocked(updater);

afterEach(() => {
  vi.clearAllMocks();
  u.findUpdate.mockResolvedValue(null);
});

const about = () => within(screen.getByRole("region", { name: "Hakkında" }));
const goSettings = async (user: Awaited<ReturnType<typeof openHome>>) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: /^Ayarlar/ }));
const found = (version: string, install = vi.fn(async () => {})) => ({ version, install });

test("sürüm gösterilir; denetleyince güncel olduğu söylenir", async () => {
  mockApi();
  const user = await openHome();
  await goSettings(user);
  expect(await about().findByText("Zeyra 0.1.0")).toBeInTheDocument();
  await user.click(about().getByRole("button", { name: "Güncellemeleri denetle" }));
  expect(await about().findByText("Zeyra güncel.")).toBeInTheDocument();
});

test("yeni sürüm bulununca Ayarlar'dan kurulur", async () => {
  mockApi({ autoUpdate: false });
  const user = await openHome();
  await goSettings(user);
  const update = found("0.2.0");
  u.findUpdate.mockResolvedValue(update);
  await user.click(about().getByRole("button", { name: "Güncellemeleri denetle" }));
  expect(await about().findByText("Zeyra 0.2.0 hazır.")).toBeInTheDocument();
  await user.click(about().getByRole("button", { name: "Kur" }));
  expect(update.install).toHaveBeenCalledTimes(1);
});

test("geliştirme sürümünde güncelleme olmadığı söylenir", async () => {
  mockApi();
  u.findUpdate.mockResolvedValue("unsupported");
  const user = await openHome();
  await goSettings(user);
  await user.click(about().getByRole("button", { name: "Güncellemeleri denetle" }));
  expect(await about().findByText("Geliştirme sürümünde güncelleme yok.")).toBeInTheDocument();
});

test("destek düğmesi Buy Me a Coffee sayfasını açar; otomatik güncelleme kaydedilir", async () => {
  const m = mockApi();
  const user = await openHome();
  await goSettings(user);
  await user.click(about().getByRole("button", { name: "Kahve ısmarla" }));
  expect(u.openLink).toHaveBeenCalledWith("https://buymeacoffee.com/vezironidev");
  await user.click(about().getByRole("switch", { name: "Otomatik güncelle" }));
  await waitFor(() => expect(m.saveSettings).toHaveBeenLastCalledWith({ ...settings, autoUpdate: false }));
});

test("açılışta otomatik güncelleme açıksa yeni sürüm kendiliğinden kurulur", async () => {
  mockApi();
  const update = found("0.2.0");
  u.findUpdate.mockResolvedValue(update);
  await openHome();
  await waitFor(() => expect(update.install).toHaveBeenCalledTimes(1));
  expect(screen.getByRole("status", { name: "Güncelleme" })).toHaveTextContent("Zeyra 0.2.0 kuruluyor");
});

test("açılışta otomatik güncelleme kapalıysa sorulur; kurulamazsa indirme bağlantısı çıkar", async () => {
  mockApi({ autoUpdate: false });
  const update = found("0.2.0", vi.fn(async () => Promise.reject("imza")));
  u.findUpdate.mockResolvedValue(update);
  const user = await openHome();
  const notice = await screen.findByRole("status", { name: "Güncelleme" });
  expect(notice).toHaveTextContent("Zeyra 0.2.0 hazır.");
  expect(update.install).not.toHaveBeenCalled();
  await user.click(within(notice).getByRole("button", { name: "Kur" }));
  await user.click(await within(notice).findByRole("button", { name: "İndir" }));
  expect(u.openLink).toHaveBeenCalledWith("https://github.com/vezironi/zeyra-app/releases/latest");
  await act(async () => {});
});
