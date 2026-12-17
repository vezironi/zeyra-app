import type { Category } from "../bindings/Category";
import type { ItemView } from "../bindings/ItemView";
import { useI18n } from "../i18n";

export type Group = { category: Category; items: ItemView[]; bytes: number };

/** Temizlikte taşınabilecek öğe: geri alınabilir ve programı kapalı. */
export const selectable = (i: ItemView) => i.reversible && !i.blockedBy;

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

export function CategoryGroup(props: {
  group: Group;
  selected: ReadonlySet<string>;
  busy: boolean;
  onSelect: (ids: string[], on: boolean) => void;
  onReveal: (id: string) => void;
  onDeletePackages: (item: ItemView) => void;
  onHover: (on: boolean) => void;
}) {
  const { t, size } = useI18n();
  const { group, selected, busy } = props;
  const text = t.category[group.category];
  const open = group.items.filter(selectable);
  const count = open.filter((i) => selected.has(i.id)).length;
  const all = open.length > 0 && count === open.length;
  const blockers = [...new Set(group.items.flatMap((i) => (i.blockedBy ? [i.blockedBy] : [])))];
  const packages = group.items.find((i) => !i.reversible);
  const safe = group.items.every((i) => i.safety === "safe");

  return (
    <section
      className="group"
      data-category={group.category}
      onMouseEnter={() => props.onHover(true)}
      onMouseLeave={() => props.onHover(false)}
    >
      {packages ? (
        <span />
      ) : (
        <input
          type="checkbox"
          aria-label={text.name}
          checked={all}
          disabled={busy || open.length === 0}
          ref={(el) => {
            if (el) el.indeterminate = count > 0 && !all;
          }}
          onChange={() => props.onSelect(open.map((i) => i.id), !all)}
        />
      )}
      <h2>
        <i aria-hidden="true" />
        {text.name}
      </h2>
      <span className="size">{size(group.bytes)}</span>
      <p>{text.what}</p>
      <span className={safe ? "class" : "class review"}>{safe ? t.safety.safe : t.safety.review}</span>
      {blockers.map((b) => (
        <p key={b} className="blocked">
          {t.cleanup.closeFirst(b)}
        </p>
      ))}
      {packages ? (
        <div className="wide">
          <button className="plain" disabled={busy} onClick={() => props.onDeletePackages(packages)}>
            {t.cleanup.deletePackages}
          </button>
        </div>
      ) : (
        <details className="wide">
          <summary>{t.cleanup.items(group.items.length)}</summary>
          <ul>
            {group.items.map((i) => (
              <li key={i.id}>
                <label title={i.displayPath} aria-label={i.label}>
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
                <button className="link" aria-label={`${t.cleanup.reveal}: ${i.label}`} onClick={() => props.onReveal(i.id)}>
                  {t.cleanup.reveal}
                </button>
                <span>{size(i.bytes)}</span>
              </li>
            ))}
          </ul>
        </details>
      )}
    </section>
  );
}
