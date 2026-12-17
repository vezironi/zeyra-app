import { api } from "../api";
import type { Settings as Values } from "../bindings/Settings";
import type { Theme } from "../bindings/Theme";
import { Select } from "../components/Select";
import { useI18n } from "../i18n";

const THEMES: Theme[] = ["system", "light", "dark"];

export function Settings({ value, onChange }: { value: Values; onChange: (v: Values) => void }) {
  const { t } = useI18n();
  return (
    <div className="page">
      <header className="head">
        <h1>{t.nav.settings}</h1>
      </header>
      <div className="box form">
        <div>
          <b>{t.settings.language}</b>
          <Select
            label={t.settings.language}
            value={value.language ?? ""}
            options={[
              { value: "", label: t.settings.systemLanguage },
              { value: "tr", label: "Türkçe" },
              { value: "en", label: "English" },
            ]}
            onChange={(v) => onChange({ ...value, language: v || null })}
          />
        </div>
        <div role="radiogroup" aria-label={t.settings.theme}>
          <b>{t.settings.theme}</b>
          <div className="segments">
            {THEMES.map((theme) => (
              <label key={theme}>
                <input
                  type="radio"
                  name="theme"
                  checked={value.theme === theme}
                  onChange={() => onChange({ ...value, theme })}
                />
                {t.settings[theme]}
              </label>
            ))}
          </div>
        </div>
      </div>
      <Folders
        title={t.settings.scanFolders}
        text={t.settings.scanFoldersText}
        value={value.scanFolders}
        onChange={(scanFolders) => onChange({ ...value, scanFolders })}
      />
      <Folders
        title={t.settings.excluded}
        text={t.settings.excludedText}
        value={value.excluded}
        onChange={(excluded) => onChange({ ...value, excluded })}
      />
    </div>
  );
}

function Folders(props: { title: string; text: string; value: string[]; onChange: (v: string[]) => void }) {
  const { t } = useI18n();
  async function add() {
    const picked = await api.pickFolder();
    if (picked && !props.value.includes(picked)) props.onChange([...props.value, picked]);
  }
  return (
    <section aria-label={props.title}>
      <h2>{props.title}</h2>
      <ul className="box form">
        {props.value.map((path) => (
          <li key={path}>
            <span className="path">{path}</span>
            <button
              className="link red"
              aria-label={t.settings.remove(path)}
              onClick={() => props.onChange(props.value.filter((p) => p !== path))}
            >
              {t.settings.removeShort}
            </button>
          </li>
        ))}
        <li>
          <button className="link" onClick={() => void add()}>
            {t.settings.add}
          </button>
        </li>
      </ul>
      <p>{props.text}</p>
    </section>
  );
}
