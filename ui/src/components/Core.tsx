import { selectable, type Group } from "./CategoryGroup";

/** Kesit: katman yüksekliği boyutla orantılı, seçilen katman dışarı kayar.
 *  Aynı bilgi listede de olduğu için yalnızca görseldir. */
export function Core(props: { groups: Group[]; selected: ReadonlySet<string>; hover: string | null }) {
  return (
    <div className="core" aria-hidden="true">
      {props.groups.map((g) => {
        const open = g.items.filter(selectable);
        const count = open.filter((i) => props.selected.has(i.id)).length;
        const out = count === 0 ? "none" : count === open.length ? "all" : "some";
        return (
          <div
            key={g.category}
            className="layer"
            data-category={g.category}
            data-out={out}
            data-hover={props.hover === g.category || undefined}
            style={{ flexGrow: g.bytes }}
          />
        );
      })}
    </div>
  );
}
