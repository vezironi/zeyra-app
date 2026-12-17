import { useCallback, useEffect, useState } from "react";
import { api } from "../api";
import { SkeletonRows } from "../components/Skeleton";
import type { Health as Values } from "../bindings/Health";
import type { StartupItem } from "../bindings/StartupItem";
import { AppIcon } from "../components/AppIcon";
import { Switch } from "../components/Switch";
import { toCoreError, useI18n } from "../i18n";
import { useIcons } from "../useIcons";

const SHOWN = 8;
const EVERY_MS = 2000;

/** Bellek, işlemci ve başlangıç öğeleri. Ölçüm yalnızca ekran açıkken sürer; program kapatılmaz. */
export function Health() {
  const { t, size } = useI18n();
  const [now, setNow] = useState<Values | null>(null);
  const [by, setBy] = useState<"memory" | "cpu">("memory");
  const [items, setItems] = useState<StartupItem[] | null>(null);
  const [note, setNote] = useState<string | null>(null);
  /** İsteği süren öğeler; ikinci tıklama "öğe değişmiş" uyarısı verirdi. */
  const [busy, setBusy] = useState<ReadonlySet<string>>(new Set());

  useEffect(() => {
    let live = true;
    let first = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    // Bir sonraki ölçüm, öncekinin bitmesinden 2 sn sonra: yavaş bilgisayarda istekler birikmez.
    const tick = () =>
      api
        .health()
        .then((h) => {
          if (!live) return;
          // İlk ölçümdeki işlemci oranı, ekranın son açılışından bu yana geçen sürenin ortalamasıdır;
          // ekranda o anki değer gibi görünmesin.
          setNow(first ? { ...h, cpu: null, programs: h.programs.map((p) => ({ ...p, cpu: null })) } : h);
          first = false;
        }, () => {})
        .finally(() => {
          if (live) timer = setTimeout(tick, EVERY_MS);
        });
    void tick();
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, []);

  const load = useCallback(() => api.startupItems().then(setItems, () => setItems([])), []);
  useEffect(() => void load(), [load]);

  async function toggle(item: StartupItem, on: boolean) {
    setNote(null);
    setBusy((old) => new Set(old).add(item.id));
    try {
      const next = await api.setStartup(item.id, on);
      setItems((old) => old?.map((i) => (i.id === next.id ? next : i)) ?? null);
    } catch (e) {
      setNote(t.error(toCoreError(e)));
      void load();
    } finally {
      setBusy((old) => {
        const next = new Set(old);
        next.delete(item.id);
        return next;
      });
    }
  }

  const percent = (v: number | null) => (v === null ? "—" : t.health.percent(Math.round(v)));
  const programs = [...(now?.programs ?? [])]
    .sort((a, b) => (by === "memory" ? b.memory - a.memory : (b.cpu ?? 0) - (a.cpu ?? 0)))
    .slice(0, SHOWN);
  const programIcons = useIcons("process", programs.map((p) => p.name));
  const startupIcons = useIcons("startup", (items ?? []).map((i) => i.id));

  return (
    <div className="page">
      <header className="head">
        <h1>{t.nav.health}</h1>
      </header>

      <div className="meters">
        <div className="box" role="group" aria-label={t.health.memory}>
          <p>{t.health.memory}</p>
          <b>{now ? t.health.of(size(now.memoryUsed), size(now.memoryTotal)) : "—"}</b>
          <Meter share={now && now.memoryTotal > 0 ? now.memoryUsed / now.memoryTotal : 0} />
        </div>
        <div className="box" role="group" aria-label={t.health.cpu}>
          <p>{t.health.cpu}</p>
          <b>{percent(now?.cpu ?? null)}</b>
          <Meter share={(now?.cpu ?? 0) / 100} />
        </div>
      </div>

      <div className="box">
        <div className="lead">
          <h2>{t.health.busiest}</h2>
          <span className="lead-buttons">
            <div className="segments" role="radiogroup" aria-label={t.health.sortBy}>
              {(["memory", "cpu"] as const).map((k) => (
                <label key={k}>
                  <input type="radio" name="by" checked={by === k} onChange={() => setBy(k)} />
                  {k === "memory" ? t.health.memory : t.health.cpu}
                </label>
              ))}
            </div>
            {now?.taskManager && (
              <button className="plain" onClick={() => void api.openTaskManager()}>
                {t.health.openTaskManager()}
              </button>
            )}
          </span>
        </div>
        {!now && <SkeletonRows label={t.health.loadingPrograms} rows={6} icon={24} action={null} meta={false} />}
        <ul className="flat" aria-label={t.health.busiest}>
          {programs.map((p) => (
            <li key={p.name} className="row">
              <AppIcon src={programIcons[p.name]} name={p.name} size={24} />
              <span>
                <b>{p.name}</b>
              </span>
              <em>{by === "memory" ? size(p.memory) : percent(p.cpu)}</em>
            </li>
          ))}
        </ul>
      </div>

      <div className="box flat">
        <div className="lead">
          <div>
            <h2>{t.health.startup}</h2>
            <p>{t.health.startupText}</p>
          </div>
        </div>
        {note && (
          <p role="alert" className="row">
            {note}
          </p>
        )}
        {!items && <SkeletonRows label={t.health.loadingStartup} rows={4} action="switch" />}
        {items?.length === 0 && <p className="row">{t.health.noStartup}</p>}
        {items?.map((i) => (
          <div key={i.id} className="row">
            <AppIcon src={startupIcons[i.id]} name={i.name} />
            <span>
              <b>{i.name}</b>
              <small>
                {[i.command, t.health.source[i.source], i.canToggle ? null : t.health.needsAdmin]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
            </span>
            <Switch
              label={i.name}
              checked={i.enabled}
              disabled={!i.canToggle}
              busy={busy.has(i.id)}
              onChange={(on) => void toggle(i, on)}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

function Meter({ share }: { share: number }) {
  const used = Math.min(1, Math.max(0, share));
  return (
    <div className="bar" aria-hidden="true">
      <i data-kind="used" style={{ flexGrow: used }} />
      <i className="free" style={{ flexGrow: 1 - used }} />
    </div>
  );
}
