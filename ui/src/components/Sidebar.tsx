import { useI18n } from "../i18n";

export type Screen = "cleanup" | "history" | "settings";
const SCREENS: Screen[] = ["cleanup", "history", "settings"];

export function Sidebar({ current, onGo }: { current: Screen; onGo: (s: Screen) => void }) {
  const { t } = useI18n();
  return (
    <nav aria-label={t.nav.label}>
      <strong>Zeyra</strong>
      {SCREENS.map((s) => (
        <button key={s} aria-current={s === current ? "page" : undefined} onClick={() => onGo(s)}>
          {t.nav[s]}
        </button>
      ))}
    </nav>
  );
}
