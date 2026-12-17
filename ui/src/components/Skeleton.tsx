import type { CSSProperties } from "react";

/** Ad ve bilgi çubuklarının genişlikleri; satırlar birbirinin kopyası gibi görünmesin. */
const WIDTHS = [
  [46, 30], [32, 42], [58, 24], [38, 36], [50, 28], [28, 40], [44, 32], [36, 26],
] as const;

/** Liste yüklenirken gerçek satırla aynı ölçüde iskelet. */
export function SkeletonRows(props: {
  label: string;
  rows?: number;
  /** Simge kutusunun boyu; 0 ise simge yok. */
  icon?: number;
  /** Sağdaki denetimin biçimi. */
  action?: "button" | "switch" | null;
  /** Bilgi satırı (ikinci çubuk). */
  meta?: boolean;
  className?: string;
}) {
  const { rows = 8, icon = 30, action = "button", meta = true } = props;
  return (
    <div className={`skeleton ${props.className ?? ""}`} role="status" aria-busy="true" aria-label={props.label}>
      {Array.from({ length: rows }, (_, i) => {
        const [name, info] = WIDTHS[i % WIDTHS.length]!;
        return (
          <div key={i} className="row skeleton-row" aria-hidden="true" style={{ "--d": `${i * 70}ms` } as CSSProperties}>
            {icon > 0 && <i className="sk sk-icon" style={{ width: icon, height: icon }} />}
            <span>
              <i className="sk" style={{ width: `${name}%` }} />
              {meta && <i className="sk sk-small" style={{ width: `${info}%` }} />}
            </span>
            <i className="sk sk-size" />
            {action === "button" && <i className="sk sk-button" />}
            {action === "switch" && <i className="sk sk-switch" />}
          </div>
        );
      })}
    </div>
  );
}
