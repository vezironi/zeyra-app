import { FolderOpen } from "lucide-react";
import type { Category } from "../bindings/Category";
import type { ItemView } from "../bindings/ItemView";
import { useI18n } from "../i18n";
import { CategoryTile } from "./Tile";

export type Group = { category: Category; items: ItemView[]; bytes: number };

/** Temizlikte taşınabilecek öğe: geri alınabilir ve programı kapalı. */
export const selectable = (i: ItemView) => i.reversible && !i.blockedBy;
export const isSafe = (g: Group) => g.items.every((i) => i.safety === "safe");

export function groupItems(items: ItemView[]): Group[] {
  const groups = new Map<Category, Group>();
  for (const i of items) {
    const g = groups.get(i.category) ?? { category: i.category, items: [], bytes: 0 };
    g.items.push(i);
    g.bytes += i.bytes;
    groups.set(i.category, g);
  }
  for (const g of groups.values()) g.items.sort((a, b) => b.bytes - a.bytes);
  return [...groups.values()].sort((a, b) => b.bytes - a.bytes);
}

type Selection = {
  selected: ReadonlySet<string>;
  busy: boolean;
  onSelect: (ids: string[], on: boolean) => void;
};

/** Orta paneldeki satır: kutu bütün kategoriyi seçer, satırın kendisi ayrıntıyı açar. */
export function CategoryRow(props: { group: Group; active: boolean; onOpen: () => void } & Selection) {
  const { t, size } = useI18n();
  const { group } = props;
  const name = t.category[group.category].name;
  const open = group.items.filter(selectable);
  const count = open.filter((i) => props.selected.has(i.id)).length;
  const all = open.length > 0 && count === open.length;
  return (
    <li data-active={props.active || undefined}>
      {group.items.some((i) => i.reversible) ? (
        <input
          type="checkbox"
          aria-label={name}
          checked={all}
          disabled={props.busy || open.length === 0}
          ref={(el) => {
            if (el) el.indeterminate = count > 0 && !all;
          }}
          onChange={() => props.onSelect(open.map((i) => i.id), !all)}
        />
      ) : (
        <i />
      )}
      <button aria-pressed={props.active} onClick={props.onOpen}>
        <CategoryTile category={group.category} size={34} />
        <span>
          <b>{name}</b>
          <small>{`${isSafe(group) ? t.safety.safe : t.safety.review}, ${t.cleanup.items(group.items.length)}`}</small>
        </span>
        <em>{size(group.bytes)}</em>
      </button>
    </li>
  );
}

/** Sağ panel: kategorinin ne olduğu ve öğeleri. */
export function CategoryDetail(
  props: { group: Group; onReveal: (id: string) => void; onDeletePackages: (item: ItemView) => void } & Selection,
) {
  const { t, size } = useI18n();
  const { group, selected, busy } = props;
  const text = t.category[group.category];
  const blockers = [...new Set(group.items.flatMap((i) => (i.blockedBy ? [i.blockedBy] : [])))];
  const packages = group.items.find((i) => !i.reversible);
  return (
    <section className="detail" aria-label={text.name}>
      <header>
        <CategoryTile category={group.category} size={56} />
        <div>
          <h2>{text.name}</h2>
          <p>
            {size(group.bytes)}
            <small className={isSafe(group) ? "tag safe" : "tag"}>
              {isSafe(group) ? t.safety.safe : t.safety.review}
            </small>
          </p>
        </div>
      </header>
      <p className="what">{text.what}</p>
      {blockers.map((b) => (
        <p key={b} className="notice">
          {t.cleanup.closeFirst(b)}
        </p>
      ))}
      {packages ? (
        <button className="danger" disabled={busy} onClick={() => props.onDeletePackages(packages)}>
          {t.cleanup.deletePackages}
        </button>
      ) : (
        <ul className="box items">
          {group.items.map((i) => (
            <li key={i.id}>
              <label aria-label={i.label}>
                <input
                  type="checkbox"
                  checked={selected.has(i.id)}
                  disabled={busy || !selectable(i)}
                  onChange={(e) => props.onSelect([i.id], e.target.checked)}
                />
                <span>
                  {i.label}
                  <small>{i.displayPath}</small>
                </span>
              </label>
              <em>{size(i.bytes)}</em>
              <button
                className="icon"
                aria-label={`${t.cleanup.reveal}: ${i.label}`}
                onClick={() => props.onReveal(i.id)}
              >
                <FolderOpen size={16} aria-hidden="true" />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
