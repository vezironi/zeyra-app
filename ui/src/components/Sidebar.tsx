import { Activity, ChartPie, House, LayoutGrid, ShieldCheck, Copy, FileStack, HardDrive, History, Settings, Sparkles, type LucideIcon } from "lucide-react";
import { useI18n } from "../i18n";
import { shortcutOf } from "../useShortcuts";
import type { Badges } from "../useStatus";
import { NAV, SCREENS, type Screen } from "../nav";
import { Tile } from "./Tile";

/** Her ekranın simgesi ve rengi; sıra ve gruplar `nav.ts`'te. */
const LOOK: Record<Screen, [LucideIcon, string]> = {
  home: [House, "#2f6fe0"],
  overview: [HardDrive, "#697281"],
  cleanup: [Sparkles, "#2f6fe0"],
  large: [FileStack, "#2e9bc6"],
  duplicates: [Copy, "#3fa35b"],
  map: [ChartPie, "#9b55d6"],
  health: [Activity, "#e0457b"],
  apps: [LayoutGrid, "#4a8df0"],
  privacy: [ShieldCheck, "#3fa35b"],
  history: [History, "#f47d1d"],
  settings: [Settings, "#8e8e93"],
};

type Item = [Screen, LucideIcon, string];
const GROUPS = NAV.map((g) => ({ name: g.name, items: g.screens.map((s): Item => [s, ...LOOK[s]]) }));

export type { Screen };
export { SCREENS };

export function Sidebar(props: { current: Screen; found: string | null; badges?: Badges; onGo: (s: Screen) => void }) {
  const { t } = useI18n();
  const button = ([s, icon, color]: Item) => (
    <button key={s} title={shortcutOf(s)} aria-current={s === props.current ? "page" : undefined} onClick={() => props.onGo(s)}>
      <Tile icon={icon} color={color} />
      <span>{t.nav[s]}</span>
      {s === "cleanup" && props.found && <small>{props.found}</small>}
      {s === "apps" && !!props.badges?.apps && <small className="count">{props.badges.apps}</small>}
      {s === "privacy" && props.badges?.privacy && (
        <i className="badge-dot" data-level={props.badges.privacy} role="img" aria-label={t.nav.badge[props.badges.privacy]} />
      )}
    </button>
  );
  return (
    <nav aria-label={t.nav.label}>
      {GROUPS.map((g) =>
        g.name ? (
          <div key={g.name} role="group" aria-labelledby={`nav-${g.name}`} className="nav-group">
            <h2 id={`nav-${g.name}`}>{t.nav.groups[g.name]}</h2>
            {g.items.map(button)}
          </div>
        ) : (
          <div key="bottom" className="nav-group bottom">
            {g.items.map(button)}
          </div>
        ),
      )}
    </nav>
  );
}
