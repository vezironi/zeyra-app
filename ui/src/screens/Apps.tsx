import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api";
import type { AppEntry } from "../bindings/AppEntry";
import type { Leftovers } from "../bindings/Leftovers";
import type { RemovalPlan } from "../bindings/RemovalPlan";
import { Dialog } from "../components/ConfirmDialog";
import { SelectionBar } from "../components/FileRow";
import { useMoving } from "../components/Moving";
import { SkeletonRows } from "../components/Skeleton";
import { AppIcon } from "../components/AppIcon";
import { CategoryTile } from "../components/Tile";
import { toCoreError, useI18n } from "../i18n";
import { totalBytes } from "../useCleanup";
import { useIcons } from "../useIcons";
import { toggled } from "./LargeFiles";

/** Kaldırıcı kapandıktan sonra kaydın gitmesi için: 2 sn'de bir, en çok 2 dakika. */
const EVERY_MS = 2000;
const TRIES = 60;
/** Kayıt gittikten sonra kaldırıcı dosyaları silmeyi sürdürebilir; kalıntılar biraz sonra aranır. */
const SETTLE_MS = 3000;

type Flow =
  | { at: "idle" }
  | { at: "asking"; app: AppEntry; plan: RemovalPlan }
  | { at: "running" | "checking" | "still" | "gone"; app: AppEntry };

const LINUX: AppEntry["kind"][] = ["apt", "dnf", "flatpak", "snap"];

/** Kurulu uygulamalar; kaldırma uygulamanın kendi kaldırıcısıyla yapılır ve geri alınamaz. */
export function Apps(props: { onLeftovers?: (count: number) => void } = {}) {
  const { t, size } = useI18n();
  const [apps, setApps] = useState<AppEntry[] | null>(null);
  const [query, setQuery] = useState("");
  const [by, setBy] = useState<"name" | "size">("name");
  const [flow, setFlow] = useState<Flow>({ at: "idle" });
  const [error, setError] = useState<string | null>(null);
  const [left, setLeft] = useState<Leftovers | null>(null);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const report = useRef(props.onLeftovers);
  report.current = props.onLeftovers;
  /** Her bekleyişte artar; bırakılan bekleyişin geç gelen yanıtı yenisini başlatmasın. */
  const waiting = useRef(0);
  const started = useRef(0);
  const [now, setNow] = useState(0);

  const loadApps = useCallback(() => api.apps().then(setApps, () => setApps([])), []);
  const loadLeft = useCallback(() => {
    setSelected(new Set());
    return api.leftovers().then(
      (l) => {
        setLeft(l);
        report.current?.(l.items.length);
      },
      () => setLeft(null),
    );
  }, []);
  useEffect(() => {
    void loadApps();
    void loadLeft();
    return () => {
      clearTimeout(timer.current);
      // Süren denetimin geç gelen yanıtı yeni bir yoklama başlatmasın.
      waiting.current += 1;
    };
  }, [loadApps, loadLeft]);
  const moving = useMoving(() => void loadLeft());

  const check = useCallback(
    async (app: AppEntry, tries: number, token = waiting.current) => {
      setFlow({ at: "checking", app });
      const still = await api.stillInstalled(app.id).catch(() => true);
      if (token !== waiting.current) return;
      if (!still) {
        setFlow({ at: "gone", app });
        void loadApps();
        timer.current = setTimeout(() => void loadLeft(), SETTLE_MS);
      } else if (tries + 1 >= TRIES) {
        setFlow({ at: "still", app });
      } else {
        timer.current = setTimeout(() => void check(app, tries + 1, token), EVERY_MS);
      }
    },
    [loadApps, loadLeft],
  );

  async function ask(app: AppEntry) {
    setError(null);
    try {
      setFlow({ at: "asking", app, plan: await api.removalPlan(app.id) });
    } catch (e) {
      setError(t.error(toCoreError(e)));
    }
  }

  async function remove(app: AppEntry) {
    started.current = Date.now();
    setNow(started.current);
    setFlow({ at: "running", app });
    const token = waiting.current;
    try {
      await api.uninstall(app.id);
      // Kaldırıcı açıkken bekleme bırakıldıysa denetim başlamaz.
      if (token !== waiting.current) return;
      void check(app, 0, token);
    } catch (e) {
      setFlow({ at: "idle" });
      setError(t.error(toCoreError(e)));
      void loadApps();
    }
  }

  const q = query.trim().toLowerCase();
  const shown = (apps ?? [])
    .filter((a) => !q || a.name.toLowerCase().includes(q) || a.publisher.toLowerCase().includes(q))
    .sort((a, b) => (by === "name" ? a.name.localeCompare(b.name) : (b.bytes ?? -1) - (a.bytes ?? -1)));
  const busy = flow.at === "running" || flow.at === "checking";
  useEffect(() => {
    if (!busy) return;
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, [busy]);
  const elapsed = Math.max(0, Math.floor((now - started.current) / 1000));

  function stopWaiting(app: AppEntry) {
    waiting.current += 1;
    clearTimeout(timer.current);
    setFlow({ at: "still", app });
  }
  const icons = useIcons("app", shown.map((a) => a.id));
  const chosen = left?.items.filter((i) => selected.has(i.id)) ?? [];

  return (
    <>
      <div className="page">
        <header className="head">
          <h1>{t.nav.apps}</h1>
        </header>
        {error && <p role="alert">{error}</p>}
        {moving.view}

        {flow.at !== "idle" && flow.at !== "asking" && (
          <div className="box lead" role="status">
            <div>
              <h2>
                {flow.at === "running" && t.apps.running(flow.app.name)}
                {flow.at === "checking" && t.apps.checking}
                {flow.at === "gone" && t.apps.gone(flow.app.name)}
                {flow.at === "still" && t.apps.still(flow.app.name)}
              </h2>
              <p>{flow.at === "still" ? t.apps.stillText : flow.at === "gone" ? t.apps.goneText : t.apps.runningText}</p>
            </div>
            {busy && (
              <span className="lead-buttons">
                <span className="elapsed" aria-label={t.apps.elapsed}>
                  {`${Math.floor(elapsed / 60)}:${String(elapsed % 60).padStart(2, "0")}`}
                </span>
                <button className="plain" onClick={() => stopWaiting(flow.app)}>
                  {t.apps.stopWaiting}
                </button>
              </span>
            )}
            {flow.at === "still" && (
              <button
                className="plain"
                onClick={() => {
                  // Yeni bekleyiş: geçen süre sıfırdan.
                  started.current = Date.now();
                  setNow(started.current);
                  void check(flow.app, TRIES - 1);
                }}
              >
                {t.apps.recheck}
              </button>
            )}
          </div>
        )}

        {left && left.items.length > 0 && (
          <div className="box">
            <div className="lead">
              <div>
                <h2>{t.apps.leftovers}</h2>
                <p>{t.apps.leftoversText}</p>
              </div>
            </div>
            <ul className="items files" aria-label={t.apps.leftovers}>
              {left.items.map((i) => (
                <li key={i.id}>
                  <label>
                    <input
                      type="checkbox"
                      checked={selected.has(i.id)}
                      disabled={moving.busy}
                      onChange={(e) => setSelected((old) => toggled(old, i.id, e.target.checked))}
                    />
                    <CategoryTile category="leftover" size={30} />
                    <span>
                      {i.label}
                      <small>{i.displayPath}</small>
                    </span>
                  </label>
                  <em>{size(i.bytes)}</em>
                </li>
              ))}
            </ul>
          </div>
        )}

        <div className="filters">
          <input
            type="search"
            className="search"
            aria-label={t.apps.search}
            placeholder={t.apps.search}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <div className="segments" role="radiogroup" aria-label={t.apps.sortBy}>
            {(["name", "size"] as const).map((k) => (
              <label key={k}>
                <input type="radio" name="apps-by" checked={by === k} onChange={() => setBy(k)} />
                {k === "name" ? t.apps.byName : t.apps.bySize}
              </label>
            ))}
          </div>
        </div>

        {apps?.length === 0 && <p>{t.apps.none}</p>}
        {apps === null && !error && <SkeletonRows className="box flat" label={t.apps.loading} />}
        <ul className="box flat" aria-label={t.apps.list} hidden={apps === null}>
          {shown.map((a) => (
            <li key={a.id} className="row">
              <AppIcon src={icons[a.id]} name={a.name} />
              <span>
                <h3 className="name">{a.name}</h3>
                <small>{[a.publisher, a.installed].filter(Boolean).join(" · ")}</small>
              </span>
              <em>{a.bytes === null ? "" : size(a.bytes)}</em>
              <button className="plain" aria-label={t.apps.removeOne(a.name)} disabled={busy} onClick={() => void ask(a)}>
                {t.apps.remove}
              </button>
            </li>
          ))}
        </ul>
      </div>

      {left && left.items.length > 0 && (
        <SelectionBar
          count={chosen.length}
          bytes={totalBytes(chosen)}
          disabled={moving.busy || chosen.length === 0}
          onMove={() =>
            moving.ask({
              scanId: left.scanId,
              ids: chosen.map((i) => i.id),
              title: t.cleanup.confirm(chosen.length, size(totalBytes(chosen))),
            })
          }
        />
      )}

      {flow.at === "asking" && (
        <Dialog title={t.apps.confirm(flow.app.name)} onCancel={() => setFlow({ at: "idle" })}>
          {LINUX.includes(flow.app.kind) && (
            <>
              <p>{t.apps.packages}</p>
              <ul className="packages" aria-label={t.apps.packages}>
                {flow.plan.removes.map((p) => (
                  <li key={p}>{p}</li>
                ))}
              </ul>
            </>
          )}
          {flow.plan.blockedBy && <p className="notice">{t.apps.blocked(flow.plan.blockedBy)}</p>}
          <p>{LINUX.includes(flow.app.kind) ? t.apps.confirmPackages : t.apps.confirmText}</p>
          <div className="buttons end">
            <button className="plain" autoFocus onClick={() => setFlow({ at: "idle" })}>
              {t.cancel}
            </button>
            <button className="danger" disabled={flow.plan.blockedBy !== null} onClick={() => void remove(flow.app)}>
              {t.apps.remove}
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
