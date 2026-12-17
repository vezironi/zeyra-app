import { Boxes, Bug, FileClock, FolderCode, Globe, Image, Package, type LucideIcon } from "lucide-react";
import type { Category } from "../bindings/Category";

/** Beyaz işaretli, renkli yuvarlak kare. */
export function Tile({ icon: Icon, color, size = 22 }: { icon: LucideIcon; color: string; size?: number }) {
  return (
    <span
      className="tile"
      aria-hidden="true"
      style={{ "--tint": color, width: size, height: size, borderRadius: size * 0.27 } as React.CSSProperties}
    >
      <Icon size={Math.round(size * 0.58)} strokeWidth={2.1} />
    </span>
  );
}

const CATEGORY: Record<Category, [LucideIcon, string]> = {
  packageCache: [Package, "#2f6fe0"],
  browserCache: [Globe, "#2e9bc6"],
  projectArtifacts: [FolderCode, "#9b55d6"],
  temp: [FileClock, "#f47d1d"],
  crashReports: [Bug, "#e5484d"],
  thumbnails: [Image, "#3fa35b"],
  systemPackageCache: [Boxes, "#697281"],
};

export function CategoryTile({ category, size }: { category: Category; size?: number }) {
  const [icon, color] = CATEGORY[category];
  return <Tile icon={icon} color={color} size={size} />;
}
