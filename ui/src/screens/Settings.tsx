import { api } from "../api";
import type { Settings as Values } from "../bindings/Settings";
import type { Theme } from "../bindings/Theme";
import { useI18n } from "../i18n";

const THEMES: Theme[] = ["system", "light", "dark"];

export function Settings({ value, onChange }: { value: Values; onChange: (v: Values) => void }) {
  const { t } = useI18n();
  return (
    <>
      <header>
        <h1>{t.nav.settings}</h1>
      </header>
      <div className="page settings">
        <label>
          <h2>{t.settings.language}</h2>
          <select
            aria-label={t.settings.language}
            value={value.language ?? ""}
            onChange={(e) => onChange({ ...value, language: e.target.value || null })}
          >
            <option value="">{t.settings.systemLanguage}</option>
            <option value="tr">Türkçe</option>
            <option value="en">English</option>
          </select>
        </label>
        <fieldset>
          <legend>{t.settings.theme}</legend>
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
        </fieldset>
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
    </>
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
      <p>{props.text}</p>
      <ul>
        {props.value.length === 0 && <li>{t.settings.none}</li>}
        {props.value.map((path) => (
          <li key={path}>
            <span className="path">{path}</span>
            <button
              className="link"
              aria-label={t.settings.remove(path)}
              onClick={() => props.onChange(props.value.filter((p) => p !== path))}
            >
              {t.settings.removeShort}
            </button>
          </li>
        ))}
      </ul>
      <button className="plain" onClick={() => void add()}>
        {t.settings.add}
      </button>
    </section>
  );
}
