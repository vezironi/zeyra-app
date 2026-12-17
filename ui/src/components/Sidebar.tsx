import { Activity, ChartPie, House, LayoutGrid, ShieldCheck, Copy, FileStack, HardDrive, History, Settings, Sparkles, type LucideIcon } from "lucide-react";
import { useI18n } from "../i18n";
import { Tile } from "./Tile";

export type Screen = "home" | "overview" | "health" | "apps" | "privacy" | "cleanup" | "map" | "large" | "duplicates" | "history" | "settings";

const ITEMS: [Screen, LucideIcon, string][] = [
  ["home", House, "#2f6fe0"],
  ["overview", HardDrive, "#697281"],
  ["health", Activity, "#e0457b"],
  ["apps", LayoutGrid, "#4a8df0"],
  ["privacy", ShieldCheck, "#3fa35b"],
  ["cleanup", Sparkles, "#2f6fe0"],
  ["map", ChartPie, "#9b55d6"],
  ["large", FileStack, "#2e9bc6"],
  ["duplicates", Copy, "#3fa35b"],
  ["history", History, "#f47d1d"],
  ["settings", Settings, "#8e8e93"],
];

export function Sidebar(props: { current: Screen; found: string | null; onGo: (s: Screen) => void }) {
  const { t } = useI18n();
  return (
    <nav aria-label={t.nav.label}>
      {ITEMS.map(([s, icon, color]) => (
        <button key={s} aria-current={s === props.current ? "page" : undefined} onClick={() => props.onGo(s)}>
          <Tile icon={icon} color={color} />
          <span>{t.nav[s]}</span>
          {s === "cleanup" && props.found && <small>{props.found}</small>}
        </button>
      ))}
    </nav>
  );
}
