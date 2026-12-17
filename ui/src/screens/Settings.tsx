import { api } from "../api";
import type { Settings as Values } from "../bindings/Settings";
import type { Theme } from "../bindings/Theme";
import { useEffect, useRef, useState } from "react";
import { Select } from "../components/Select";
import { Switch } from "../components/Switch";
import { Coffee } from "lucide-react";
import { toCoreError, useI18n } from "../i18n";
import { appVersion, COFFEE_URL, findUpdate, openLink, type FoundUpdate } from "../updater";

const THEMES: Theme[] = ["system", "light", "dark"];
const LARGE_MB = [50, 100, 500, 1024];
const LOW_SPACE = [5, 10, 15, 20];
const DEFINITION_DAYS = [3, 7, 14];

const SAVED_MS = 1500;

/** `onSave` kaydedilince `true` döner. */
export function Settings({
  value,
  onSave,
  onInstall,
}: {
  value: Values;
  onSave: (v: Values) => Promise<boolean>;
  /** Bulunan sürümü kurar; ilerleme sağ alttaki bildirimde görünür. */
  onInstall?: (u: FoundUpdate) => void;
}) {
  const { t, size } = useI18n();
  const [selfStart, setSelfStart] = useState<boolean | null>(null);
  const [selfBusy, setSelfBusy] = useState(false);
  const [selfError, setSelfError] = useState<string | null>(null);
  const [saved, setSaved] = useState(0);
  const [picking, setPicking] = useState(false);
  const hide = useRef<ReturnType<typeof setTimeout>>(undefined);
  const readSelf = () => api.selfStartup().then(setSelfStart, () => setSelfStart(null));
  useEffect(() => {
    void readSelf();
    return () => clearTimeout(hide.current);
  }, []);

  function showSaved() {
    setSaved((n) => n + 1);
    clearTimeout(hide.current);
    hide.current = setTimeout(() => setSaved(0), SAVED_MS);
  }
  const onChange = (v: Values) =>
    void onSave(v).then((ok) => {
      if (ok) showSaved();
    });

  async function toggleSelfStart(on: boolean) {
    setSelfStart(on);
    setSelfBusy(true);
    setSelfError(null);
    try {
      await api.setSelfStartup(on);
      showSaved();
    } catch (e) {
      setSelfError(t.error(toCoreError(e)));
      // Yazma yarım kalmış olabilir; anahtar sistemdeki gerçek durumu göstersin.
      await readSelf();
    } finally {
      setSelfBusy(false);
    }
  }
  return (
    <div className="page">
      <header className="head">
        <h1>{t.nav.settings}</h1>
        {/* Canlı bölge hep yerinde; yalnızca içi değişir ki ekran okuyucu duyursun. */}
        <span className="saved-slot" role="status">
          {saved > 0 && (
            <span key={saved} className="saved">
              {t.settings.saved}
            </span>
          )}
        </span>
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
      <section aria-label={t.settings.scanning}>
        <h2>{t.settings.scanning}</h2>
        <div className="box form">
          <div>
            <span>
              <b>{t.settings.scanOnStart}</b>
              <small>{t.settings.scanOnStartText}</small>
            </span>
            <Switch label={t.settings.scanOnStart} checked={value.scanOnStart} onChange={(on) => onChange({ ...value, scanOnStart: on })} />
          </div>
          <div>
            <b>{t.settings.largeThreshold}</b>
            <Select
              label={t.settings.largeThreshold}
              value={String(value.largeThresholdMb)}
              options={LARGE_MB.map((mb) => ({ value: String(mb), label: size(mb * 1024 ** 2).replace(/[.,]0 /, " ") }))}
              onChange={(v) => onChange({ ...value, largeThresholdMb: Number(v) })}
            />
          </div>
        </div>
      </section>
      <section aria-label={t.settings.alerts}>
        <h2>{t.settings.alerts}</h2>
        <div className="box form">
          <div>
            <b>{t.settings.lowSpace}</b>
            <Select
              label={t.settings.lowSpace}
              value={String(value.lowSpacePercent)}
              options={LOW_SPACE.map((n) => ({ value: String(n), label: t.health.percent(n) }))}
              onChange={(v) => onChange({ ...value, lowSpacePercent: Number(v) })}
            />
          </div>
          <div>
            <b>{t.settings.definitions}</b>
            <Select
              label={t.settings.definitions}
              value={String(value.definitionsMaxDays)}
              options={DEFINITION_DAYS.map((n) => ({ value: String(n), label: t.settings.days(n) }))}
              onChange={(v) => onChange({ ...value, definitionsMaxDays: Number(v) })}
            />
          </div>
        </div>
      </section>
      <section aria-label={t.settings.startup}>
        <h2>{t.settings.startup}</h2>
        <div className="box form">
          <div>
            <span>
              <b>{t.settings.startWithComputer}</b>
              <small>{t.settings.startWithComputerText}</small>
            </span>
            <Switch
              label={t.settings.startWithComputer}
              checked={selfStart ?? false}
              disabled={selfStart === null}
              busy={selfBusy}
              onChange={(on) => void toggleSelfStart(on)}
            />
          </div>
          {selfError && (
            <p role="alert" className="notice">
              {selfError}
            </p>
          )}
        </div>
      </section>
      <Folders
        title={t.settings.scanFolders}
        text={t.settings.scanFoldersText}
        value={value.scanFolders}
        onChange={(scanFolders) => onChange({ ...value, scanFolders })}
        picking={picking}
        setPicking={setPicking}
      />
      <Folders
        title={t.settings.excluded}
        text={t.settings.excludedText}
        value={value.excluded}
        onChange={(excluded) => onChange({ ...value, excluded })}
        picking={picking}
        setPicking={setPicking}
      />
      <About autoUpdate={value.autoUpdate} onAuto={(autoUpdate) => onChange({ ...value, autoUpdate })} onInstall={onInstall} />
    </div>
  );
}

type Check =
  | { at: "idle" | "checking" | "current" | "unsupported" }
  | { at: "found"; update: FoundUpdate }
  | { at: "failed"; error: string };

/** Sürüm, güncelleme denetimi ve gönüllü destek. */
function About(props: { autoUpdate: boolean; onAuto: (on: boolean) => void; onInstall?: (u: FoundUpdate) => void }) {
  const { t } = useI18n();
  const [version, setVersion] = useState("");
  const [check, setCheck] = useState<Check>({ at: "idle" });
  useEffect(() => {
    appVersion().then(setVersion, () => {});
  }, []);
  async function run() {
    setCheck({ at: "checking" });
    try {
      const u = await findUpdate();
      setCheck(u === "unsupported" ? { at: "unsupported" } : u ? { at: "found", update: u } : { at: "current" });
    } catch (e) {
      setCheck({ at: "failed", error: String(e) });
    }
  }
  const status =
    check.at === "checking"
      ? t.settings.checking
      : check.at === "current"
        ? t.settings.upToDate
        : check.at === "unsupported"
          ? t.settings.devBuild
          : check.at === "found"
            ? t.update.ready(check.update.version)
            : check.at === "failed"
              ? t.settings.checkFailed(check.error)
              : null;
  return (
    <section aria-label={t.settings.about}>
      <h2>{t.settings.about}</h2>
      <div className="box form">
        <div>
          <span>
            <b>{version ? t.settings.version(version) : "Zeyra"}</b>
            {status && <small aria-live="polite">{status}</small>}
          </span>
          {check.at === "found" ? (
            <button className="primary" onClick={() => props.onInstall?.(check.update)}>
              {t.update.install}
            </button>
          ) : (
            <button className="plain" disabled={check.at === "checking"} onClick={() => void run()}>
              {t.settings.check}
            </button>
          )}
        </div>
        <div>
          <span>
            <b>{t.settings.autoUpdate}</b>
            <small>{t.settings.autoUpdateText}</small>
          </span>
          <Switch label={t.settings.autoUpdate} checked={props.autoUpdate} onChange={props.onAuto} />
        </div>
        <div>
          <span>
            <b>{t.settings.support}</b>
            <small>{t.settings.supportText}</small>
          </span>
          <button className="plain coffee" onClick={() => void openLink(COFFEE_URL)}>
            <Coffee size={15} aria-hidden="true" />
            {t.settings.coffee}
          </button>
        </div>
      </div>
    </section>
  );
}

function Folders(props: {
  title: string;
  text: string;
  value: string[];
  onChange: (v: string[]) => void;
  /** Bir seçme penceresi açıkken (iki bölümden herhangi birinde) ikincisi açılmaz. */
  picking: boolean;
  setPicking: (on: boolean) => void;
}) {
  const { t } = useI18n();
  async function add() {
    props.setPicking(true);
    try {
      const picked = await api.pickFolder();
      if (picked && !props.value.includes(picked)) props.onChange([...props.value, picked]);
    } finally {
      props.setPicking(false);
    }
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
          <button className="link" disabled={props.picking} onClick={() => void add()}>
            {t.settings.add}
          </button>
        </li>
      </ul>
      <p>{props.text}</p>
    </section>
  );
}
