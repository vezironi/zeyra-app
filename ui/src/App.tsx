import { useEffect, useState } from "react";
import { api } from "./api";
import type { Settings as Values } from "./bindings/Settings";
import { Sidebar, type Screen } from "./components/Sidebar";
import { en } from "./i18n/en";
import { tr } from "./i18n/tr";
import { LangContext, resolveLang, toCoreError } from "./i18n";
import { Cleanup } from "./screens/Cleanup";
import { History } from "./screens/History";
import { Settings } from "./screens/Settings";
import { Welcome } from "./screens/Welcome";

export function App() {
  const [settings, setSettings] = useState<Values | null>(null);
  // Kullanıcı görene kadar durur; kaydetmek uyarıyı kaldırmaz.
  const [reset, setReset] = useState({ settings: false, history: false });
  const [screen, setScreen] = useState<Screen>("cleanup");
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

  if (!settings) return error ? <p role="alert">{error}</p> : null;

  async function change(next: Values) {
    const old = settings;
    setSettings(next);
    setError(null);
    try {
      await api.saveSettings(next);
    } catch (e) {
      setSettings(old);
      setError(t.error(toCoreError(e)));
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
        {notices}
        <Welcome onStart={() => void change({ ...settings, onboarded: true })} />
      </LangContext>
    );
  }

  return (
    <LangContext value={lang}>
      <div className="window">
        <Sidebar current={screen} onGo={setScreen} />
        <main>
          {notices}
          {/* Tarama sonucu ve süren taşıma, ekran değişince kaybolmasın. */}
          <div className="screen" hidden={screen !== "cleanup"}>
            <Cleanup hasScanFolders={settings.scanFolders.length > 0} />
          </div>
          {screen === "history" && (
            <div className="screen">
              <History />
            </div>
          )}
          {screen === "settings" && (
            <div className="screen">
              <Settings value={settings} onChange={(v) => void change(v)} />
            </div>
          )}
        </main>
      </div>
    </LangContext>
  );
}
