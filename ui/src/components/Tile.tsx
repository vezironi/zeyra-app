import {
  Cookie,
  History,
  PackageX,
  AppWindow,
  Archive,
  Boxes,
  Bug,
  Cog,
  Copy,
  Database,
  File,
  FileClock,
  FileText,
  Film,
  Folder,
  FolderCode,
  Globe,
  Image,
  Music,
  Package,
  Trash2,
  type LucideIcon,
} from "lucide-react";
import type { Category } from "../bindings/Category";
import type { UsageKind } from "../bindings/UsageKind";

/** Beyaz işaretli, renkli yuvarlak kare. */
export function Tile({ icon: Icon, color, size = 22 }: { icon: LucideIcon; color: string; size?: number }) {
  return (
    <span
      className="tile"
      aria-hidden="true"
      data-icon={size}
      style={{ "--tint": color, width: size, height: size, borderRadius: size * 0.27 } as React.CSSProperties}
    >
      <Icon size={Math.round(size * 0.58)} strokeWidth={2.1} />
    </span>
  );
}

const KIND: Record<UsageKind, [LucideIcon, string]> = {
  system: [Cog, "#8e8e93"],
  apps: [AppWindow, "#e5484d"],
  appData: [Database, "#f47d1d"],
  developer: [FolderCode, "#9b55d6"],
  documents: [FileText, "#2f6fe0"],
  photos: [Image, "#d9a514"],
  videos: [Film, "#2e9bc6"],
  music: [Music, "#e05692"],
  archives: [Archive, "#3fa35b"],
  trash: [Trash2, "#8a6a52"],
  other: [File, "#697281"],
  unmeasured: [File, "#8e8e93"],
};

/** `null`: klasör. */
export function KindTile({ kind, size }: { kind: UsageKind | null; size?: number }) {
  const [icon, color] = kind ? KIND[kind] : ([Folder, "#4a8df0"] as const);
  return <Tile icon={icon} color={color} size={size} />;
}

const CATEGORY: Record<Category, [LucideIcon, string]> = {
  packageCache: [Package, "#2f6fe0"],
  browserCache: [Globe, "#2e9bc6"],
  projectArtifacts: [FolderCode, "#9b55d6"],
  temp: [FileClock, "#f47d1d"],
  crashReports: [Bug, "#e5484d"],
  thumbnails: [Image, "#3fa35b"],
  systemPackageCache: [Boxes, "#697281"],
  largeFile: [File, "#2f6fe0"],
  duplicate: [Copy, "#3fa35b"],
  mapItem: [Folder, "#4a8df0"],
  leftover: [PackageX, "#e0457b"],
  browserHistory: [History, "#f47d1d"],
  browserCookies: [Cookie, "#9b55d6"],
};

export function CategoryTile({ category, size }: { category: Category; size?: number }) {
  const [icon, color] = CATEGORY[category];
  return <Tile icon={icon} color={color} size={size} />;
}
