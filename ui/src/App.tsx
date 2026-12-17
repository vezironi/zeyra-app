import { useEffect, useState } from "react";
import { api } from "./api";
import type { Settings } from "./bindings/Settings";
import { Sidebar, type Screen } from "./components/Sidebar";
import { LangContext, resolveLang } from "./i18n";
import { Cleanup } from "./screens/Cleanup";

export function App() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [screen, setScreen] = useState<Screen>("cleanup");

  useEffect(() => {
    void api.startup().then((s) => setSettings(s.settings));
  }, []);

  if (!settings) return null;
  return (
    <LangContext value={resolveLang(settings.language)}>
      <div className="window">
        <Sidebar current={screen} onGo={setScreen} />
        <main>
          <Cleanup hasScanFolders={settings.scanFolders.length > 0} />
        </main>
      </div>
    </LangContext>
  );
}
