import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api";
import { SkeletonRows } from "../components/Skeleton";
import type { Category } from "../bindings/Category";
import type { Check } from "../bindings/Check";
import type { PrivacyScan } from "../bindings/PrivacyScan";
import type { SecurityStatus } from "../bindings/SecurityStatus";
import { SelectionBar } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { CategoryTile } from "../components/Tile";
import { useI18n } from "../i18n";
import type { Dict } from "../i18n/tr";
import { totalBytes } from "../useCleanup";

type Row = { key: string; label: string; category: Category; ids: string[]; bytes: number; blockedBy: string | null };

/** Aynı profil ve türdeki dosyalar tek satır; seçmek hepsini seçer. */
function rows(scan: PrivacyScan | null): Row[] {
  const out = new Map<string, Row>();
  for (const i of scan?.items ?? []) {
    const key = `${i.label}|${i.category}`;
    const r = out.get(key) ?? { key, label: i.label, category: i.category, ids: [], bytes: 0, blockedBy: null };
    r.ids.push(i.id);
    r.bytes += i.bytes;
    r.blockedBy = r.blockedBy ?? i.blockedBy;
    out.set(key, r);
  }
  return [...out.values()];
}

/** Güvenlik durumu (yalnızca okunur) ve tarayıcı geçmişi ile çerezleri (çöpe, geri alınabilir). */
export function Privacy(props: { onSecurity?: (s: SecurityStatus) => void } = {}) {
  const { t, size } = useI18n();
  const [security, setSecurity] = useState<SecurityStatus | null>(null);
  const [scan, setScan] = useState<PrivacyScan | null>(null);
  const [scanFailed, setScanFailed] = useState(false);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());

  const load = useCallback(() => {
    setSelected(new Set());
    setScanFailed(false);
    return api.privacyScan().then(setScan, () => {
      setScan(null);
      setScanFailed(true);
    });
  }, []);
  const report = useRef(props.onSecurity);
  report.current = props.onSecurity;
  useEffect(() => {
    api.security().then(
      (s) => {
        setSecurity(s);
        report.current?.(s);
      },
      () => setSecurity({ items: [], readable: false, canOpen: false }),
    );
    void load();
  }, [load]);
  const moving = useMoving(() => void load());

  const all = rows(scan);
  const chosen = all.filter((r) => selected.has(r.key));
  const describe = (c: Check) => describeCheck(t, c);
  const troubled = security?.items.some((i) => i.level !== "good") ?? false;

  return (
    <>
      <div className="page">
        <header className="head">
          <h1>{t.nav.privacy}</h1>
        </header>
        {moving.view}

        <div className="box">
          <div className="lead">
            <h2>{t.privacy.security}</h2>
            {security?.canOpen && troubled && (
              <button className="plain" onClick={() => void api.openSecurity()}>
                {t.privacy.openSecurity}
              </button>
            )}
          </div>
          {!security && <SkeletonRows label={t.privacy.loadingSecurity} rows={4} icon={0} action={null} meta={false} />}
          {security && !security.readable && <p className="row">{t.privacy.unreadable}</p>}
          {security?.readable && (
            <ul className="flat" aria-label={t.privacy.security}>
              {security.items.map((i, n) => {
                const [name, value] = describe(i.check);
                return (
                  <li key={n} className="row" data-level={i.level}>
                    <span>
                      <i className="dot" aria-hidden="true" />
                      <b>{name}</b>
                    </span>
                    <em>{value}</em>
                  </li>
                );
              })}
            </ul>
          )}
        </div>

        <div className="box">
          <div className="lead">
            <div>
              <h2>{t.privacy.traces}</h2>
              <p>{t.privacy.tracesText}</p>
            </div>
          </div>
          {scan && all.length === 0 && <p className="row">{t.privacy.none}</p>}
          {scanFailed && (
            <p role="alert" className="row">
              {t.privacy.scanFailed}
            </p>
          )}
          <ul className="items files" aria-label={t.privacy.traces}>
            {all.map((r) => (
              <li key={r.key}>
                <label>
                  <input
                    type="checkbox"
                    checked={selected.has(r.key)}
                    disabled={moving.busy || r.blockedBy !== null}
                    onChange={(e) =>
                      setSelected((old) => {
                        const next = new Set(old);
                        if (e.target.checked) next.add(r.key);
                        else next.delete(r.key);
                        return next;
                      })
                    }
                  />
                  <CategoryTile category={r.category} size={30} />
                  <span>
                    {r.label} · {t.category[r.category].name}
                    <small>{r.blockedBy ? t.cleanup.closeFirst(r.blockedBy) : t.category[r.category].what}</small>
                  </span>
                </label>
                <em>{size(r.bytes)}</em>
              </li>
            ))}
          </ul>
        </div>
      </div>

      {scan && all.length > 0 && (
        <SelectionBar
          count={chosen.reduce((n, r) => n + r.ids.length, 0)}
          bytes={totalBytes(chosen)}
          disabled={moving.busy || chosen.length === 0}
          onMove={() =>
            moving.ask({
              scanId: scan.scanId,
              ids: chosen.flatMap((r) => r.ids),
              // Ekranda görülen satırlar sayılır; bir satırın birden çok dosyası olabilir.
              title: t.cleanup.confirm(chosen.length, size(totalBytes(chosen))),
              note: chosen.some((r) => r.category === "browserCookies") ? t.privacy.signOut : undefined,
            })
          }
        />
      )}
    </>
  );
}

/** Güvenlik satırının adı ve değeri; Ana Sayfa da kullanır. */
export function describeCheck(t: Dict, c: Check): [string, string] {
  const onOff = (on: boolean) => (on ? t.privacy.on : t.privacy.off);
  switch (c.kind) {
    case "realTime":
      return [t.privacy.realTime, onOff(c.on)];
    case "definitions":
      return [t.privacy.definitions, t.privacy.daysAgo(c.days)];
    case "antivirus":
      return [c.name, c.on && !c.upToDate ? t.privacy.outdated : onOff(c.on)];
    case "firewall":
      return [t.privacy.firewall(t.privacy.profile[c.profile as keyof typeof t.privacy.profile] ?? c.profile), onOff(c.on)];
    case "noFirewall":
      return [t.privacy.firewall(""), t.privacy.inactive];
  }
}
