import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check } from "@tauri-apps/plugin-updater";

/** Gönüllü destek (Ayarlar > Hakkında). */
export const COFFEE_URL = "https://buymeacoffee.com/vezironidev";
/** Kendi kendine kurulamayan paketler (deb, rpm) için. */
export const RELEASES_URL = "https://github.com/vezironi/zeyra-app/releases/latest";

export type FoundUpdate = { version: string; install: () => Promise<void> };

/** Yayınları `.github/workflows/release.yml` imzalayıp yayımlar; geliştirme derlemesi hiç güncellenmez. */
const supported = "__TAURI_INTERNALS__" in window && import.meta.env.PROD;

export const appVersion = (): Promise<string> => getVersion();

/** `"unsupported"`: geliştirme derlemesi; `null`: güncel. Kurulum bitince program yeniden başlar. */
export async function findUpdate(): Promise<FoundUpdate | "unsupported" | null> {
  if (!supported) return "unsupported";
  const update = await check();
  if (!update) return null;
  return {
    version: update.version,
    install: async () => {
      await update.downloadAndInstall();
      await relaunch();
    },
  };
}

/** Yalnızca izin verilen iki adres açılabilir (capabilities). */
export const openLink = (url: string): Promise<void> => openUrl(url);
