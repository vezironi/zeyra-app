import { useEffect, useRef, useState } from "react";
import { api } from "./api";
import type { Category } from "./bindings/Category";
import type { Settings as Values } from "./bindings/Settings";
import { SCREENS, Sidebar, type Screen } from "./components/Sidebar";
import { formatBytes } from "./format";
import { en } from "./i18n/en";
import { tr } from "./i18n/tr";
import { Titlebar } from "./components/Titlebar";
import { ToastContext, useToastHost } from "./components/Toast";
import { LangContext, resolveLang, toCoreError } from "./i18n";
import { Apps } from "./screens/Apps";
import { Cleanup } from "./screens/Cleanup";
import { DiskMap } from "./screens/DiskMap";
import { Duplicates } from "./screens/Duplicates";
import { Health } from "./screens/Health";
import { History } from "./screens/History";
import { Home } from "./screens/Home";
import { LargeFiles } from "./screens/LargeFiles";
import { Overview } from "./screens/Overview";
import { Privacy } from "./screens/Privacy";
import { Settings } from "./screens/Settings";
import { Welcome } from "./screens/Welcome";
import { useCare } from "./useCare";
import { movableBytes, useCleanup, type CleanupState } from "./useCleanup";
import { useDisks } from "./useDisks";
import { useFiles } from "./useFiles";
import { useShortcuts } from "./useShortcuts";
import { useStatus } from "./useStatus";
import { useUpdate } from "./useUpdate";
import { UpdateNotice } from "./components/UpdateNotice";

const SCREEN_KEY = "zeyra.screen";

/** Son açık ekran; yoksa ya da artık yoksa Ana Sayfa. */
function remembered(): Screen {
  try {
    const s = localStorage.getItem(SCREEN_KEY);
    return SCREENS.find((x) => x === s) ?? "home";
  } catch {
    return "home";
  }
}

export function App() {
  const [settings, setSettings] = useState<Values | null>(null);
  // Kullanıcı görene kadar durur; kaydetmek uyarıyı kaldırmaz.
  const [reset, setReset] = useState({ settings: false, history: false });
  const [screen, setScreen] = useState<Screen>(remembered);
  useEffect(() => {
    try {
      localStorage.setItem(SCREEN_KEY, screen);
    } catch {
      // Depolama kapalıysa yalnızca hatırlanmaz.
    }
  }, [screen]);
  const [mount, setMount] = useState<string | null>(null);
  const [active, setActive] = useState<Category | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.startup().then(
      (s) => {
        setSettings(s.settings);
        setReset({ settings: s.settingsWereReset, history: s.historyWasReset });
      },
      (e) => setError(String(e)),
    );
  }, []);

  const lang = resolveLang(settings?.language ?? null);
  const t = lang === "tr" ? tr : en;
  const theme = settings?.theme ?? "system";
  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dataset.theme = theme;
  }, [lang, theme]);

  const d = useDisks(settings?.onboarded ?? false);
  const f = useFiles(settings?.onboarded ?? false, d);
  const host = useToastHost(() => setScreen("history"));
  // Bildirimden geri alınınca Temizlik'in sonuç düğmeleri en güncel durumla yenilenir.
  const latest = useRef<CleanupState | null>(null);
  const c = useCleanup(settings?.onboarded ?? false, t, lang, settings?.scanOnStart ?? true, (r) =>
    host.toast.moved(r, () => latest.current?.refreshUndo()),
  );
  latest.current = c;
  const care = useCare(c, f, d);
  const status = useStatus(settings?.onboarded ?? false, settings?.scanOnStart ?? true);
  useShortcuts(setScreen, settings?.onboarded ?? false);
  const update = useUpdate(settings?.onboarded ?? false, settings?.autoUpdate ?? true);
  // Bakım kalıntıları da arar; özetteki sayı rozeti günceller.
  const careLeft = care.summary?.leftovers?.count;
  const { onLeftovers } = status;
  useEffect(() => {
    if (careLeft !== undefined) onLeftovers(careLeft);
  }, [careLeft, onLeftovers]);

  if (!settings) return error ? <p role="alert">{error}</p> : null;

  async function change(next: Values): Promise<boolean> {
    const old = settings;
    setSettings(next);
    setError(null);
    try {
      await api.saveSettings(next);
      // Eşik çekirdekte okunur; özetteki büyük dosya sayısı yeni eşikle yeniden istenir.
      if (next.largeThresholdMb !== old?.largeThresholdMb) care.refresh();
      return true;
    } catch (e) {
      setSettings(old);
      setError(t.error(toCoreError(e)));
      return false;
    }
  }

  const notices = (
    <>
      {(reset.settings || reset.history) && (
        <div role="alert" className="banner">
          {reset.settings && <p>{t.settings.wasReset}</p>}
          {reset.history && <p>{t.settings.historyWasReset}</p>}
          {reset.settings && settings.onboarded && (
            <button className="link" onClick={() => setScreen("settings")}>
              {t.settings.openSettings}
            </button>
          )}{" "}
          <button className="link" onClick={() => setReset({ settings: false, history: false })}>
            {t.settings.gotIt}
          </button>
        </div>
      )}
      {error && (
        <p role="alert" className="banner">
          {error}
        </p>
      )}
    </>
  );

  if (!settings.onboarded) {
    return (
      <LangContext value={lang}>
        <Titlebar />
        {notices}
        <Welcome
          onStart={() => {
            // Ayarlar sıfırlanıp karşılama yeniden görüldüyse eski hatırlanan ekran değil, Ana Sayfa.
            setScreen("home");
            void change({ ...settings, onboarded: true });
          }}
        />
      </LangContext>
    );
  }

  return (
    <LangContext value={lang}>
      <Titlebar />
      <div className="window">
        <Sidebar
          current={screen}
          found={c.phase.at === "ready" && c.items.length > 0 ? formatBytes(movableBytes(c.items), lang) : null}
          badges={status.badges}
          onGo={setScreen}
        />
        <main>
          {notices}
          <ToastContext value={host.toast}>
            <div className="screen" key={screen}>
              {screen === "overview" && (
                <Overview
                  c={c}
                  d={d}
                  care={care}
                  onDuplicates={() => setScreen("duplicates")}
                  onLarge={() => setScreen("large")}
                  onApps={() => setScreen("apps")}
                  onOpen={(category) => {
                    setActive(category ?? null);
                    setScreen("cleanup");
                  }}
                  onHistory={() => setScreen("history")}
                  onMap={(m) => {
                    setMount(m);
                    setScreen("map");
                  }}
                />
              )}
              {screen === "cleanup" && (
                <Cleanup
                  c={c}
                  hasScanFolders={settings.scanFolders.length > 0}
                  active={active}
                  onActive={setActive}
                />
              )}
              {screen === "map" && <DiskMap f={f} d={d} mount={mount} onMount={setMount} />}
              {screen === "large" && <LargeFiles f={f} d={d} threshold={settings.largeThresholdMb} />}
              {screen === "duplicates" && <Duplicates f={f} d={d} />}
              {screen === "home" && <Home
                  c={c}
                  care={care}
                  d={d}
                  security={status.security}
                  onGo={setScreen}
                  lowSpacePercent={settings.lowSpacePercent}
                scanOnStart={settings.scanOnStart}
                  onMap={(m) => {
                    setMount(m);
                    setScreen("map");
                  }}
                />}
              {screen === "health" && <Health />}
              {screen === "apps" && (
                <Apps
                  onLeftovers={(n) => {
                    status.onLeftovers(n);
                    // Ana Sayfa uyarısı ve Akıllı Bakım satırı da yeni sayıyı göstersin.
                    care.refresh();
                  }}
                />
              )}
              {screen === "privacy" && <Privacy onSecurity={status.onSecurity} />}
              {screen === "history" && <History />}
              {screen === "settings" && <Settings value={settings} onSave={change} onInstall={(u) => void update.install(u)} />}
            </div>
            {host.view}
            <UpdateNotice u={update} />
          </ToastContext>
        </main>
      </div>
    </LangContext>
  );
}
