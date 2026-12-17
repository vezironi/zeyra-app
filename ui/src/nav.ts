/** Ekranlar ve kenar çubuğundaki sıraları. Sidebar ile kısayollar ikisi de buradan okur. */
export type Screen = "home" | "overview" | "health" | "apps" | "privacy" | "cleanup" | "map" | "large" | "duplicates" | "history" | "settings";

export type GroupName = "general" | "cleanup" | "computer";

/** Başlıklı gruplar; sonuncusu başlıksızdır ve en altta durur. */
export const NAV: { name: GroupName | null; screens: Screen[] }[] = [
  { name: "general", screens: ["home", "overview"] },
  { name: "cleanup", screens: ["cleanup", "large", "duplicates", "map"] },
  { name: "computer", screens: ["health", "apps", "privacy"] },
  { name: null, screens: ["history", "settings"] },
];

/** Kenar çubuğundaki sırayla bütün ekranlar. */
export const SCREENS: Screen[] = NAV.flatMap((g) => g.screens);
