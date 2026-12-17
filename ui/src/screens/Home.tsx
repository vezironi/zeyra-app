import { ChevronRight } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { api } from "../api";
import { SkeletonRows } from "../components/Skeleton";
import type { AppEntry } from "../bindings/AppEntry";
import type { Health } from "../bindings/Health";
import type { OperationView } from "../bindings/OperationView";
import type { SecurityStatus } from "../bindings/SecurityStatus";
import type { StartupItem } from "../bindings/StartupItem";
import { AppIcon } from "../components/AppIcon";
import { canUndo, OperationActions } from "../components/OperationActions";
import type { Screen } from "../components/Sidebar";
import { CategoryTile } from "../components/Tile";
import { useI18n } from "../i18n";
import type { CareState } from "../useCare";
import { totalBytes, type CleanupState } from "../useCleanup";
import { diskName, type DisksState } from "../useDisks";
import { useIcons } from "../useIcons";
import { movedRecords } from "./History";
import { Disk, diskOf } from "./Overview";
import { describeCheck } from "./Privacy";


/** Bütün sayfaların özeti. Hafif okumalar yapar; hiçbir şey taşımaz, ağır tarama başlatmaz. */
export function Home(props: {
  c: CleanupState;
  care: CareState;
  d: DisksState;
  onGo: (s: Screen) => void;
  onMap: (mount: string) => void;
  /** Uygulama düzeyinde bir kez okunur. */
  security: SecurityStatus | null;
  /** Diskte bundan az boş yer kalınca (yüzde) uyarılır. */
  lowSpacePercent?: number;
  /** Açılışta tarama ayarı. */
  scanOnStart?: boolean;
}) {
  const { t, size, date } = useI18n();
  const { c, care, d, security } = props;
  const [health, setHealth] = useState<Health | null>(null);
  const [startup, setStartup] = useState<StartupItem[] | null>(null);
  const [apps, setApps] = useState<AppEntry[] | null>(null);
  const [last, setLast] = useState<OperationView | null>(null);
  const [undo, setUndo] = useState(0);

  useEffect(() => {
    api.health().then(setHealth, () => {});
    api.startupItems().then(setStartup, () => setStartup([]));
    api.apps().then(setApps, () => setApps([]));
  }, []);
  useEffect(() => {
    api.listHistory().then((ops) => setLast(ops.find((o) => movedRecords(o).length > 0) ?? null), () => {});
  }, [undo]);

  const s = care.summary;
  // Açılışta tarama kapalıysa ve henüz hiçbir şey taranmadıysa.
  // Açılışta tarama açıksa ilk tarama başlayana kadar beklenir; kart bir an görünüp kaybolmasın.
  const notScanned =
    !s?.scanId &&
    c.phase.at === "idle" &&
    (care.step === "idle" || care.step === "ready") &&
    (!props.scanOnStart || c.scanned);
  const busiest = (health?.programs ?? []).slice(0, 5);
  // Boyutu bilinenler büyükten küçüğe; hiçbirinin boyutu bilinmiyorsa (Linux paketleri) ada göre.
  const sized = (apps ?? []).filter((a) => a.bytes !== null);
  const biggest = (
    sized.length > 0
      ? sized.sort((a, b) => b.bytes! - a.bytes!)
      : [...(apps ?? [])].sort((a, b) => a.name.localeCompare(b.name))
  ).slice(0, 5);
  const programIcons = useIcons("process", busiest.map((p) => p.name));
  const appIcons = useIcons("app", biggest.map((a) => a.id));

  const troubles = security?.readable ? security.items.filter((i) => i.level !== "good") : [];
  const securityValue = !security ? "…" : !security.readable ? "—" : troubles.some((i) => i.level === "problem") ? t.home.problem : troubles.length > 0 ? t.home.warning : t.home.protected;
  const enabled = startup?.filter((i) => i.enabled).length ?? 0;

  const alerts: { text: string; go: Screen }[] = [
    ...troubles.map((i) => {
      const [name, value] = describeCheck(t, i.check);
      return { text: `${name}: ${value}`, go: "privacy" as Screen };
    }),
    ...(d.disks ?? [])
      .filter((x) => x.totalBytes > 0 && (x.freeBytes / x.totalBytes) * 100 < (props.lowSpacePercent ?? 10))
      .map((x) => ({ text: t.home.lowSpace(diskName(x), Math.floor((x.freeBytes / x.totalBytes) * 100)), go: "map" as Screen })),
    ...(s?.leftovers && s.leftovers.count > 0 ? [{ text: t.home.leftovers(s.leftovers.count), go: "apps" as Screen }] : []),
  ];

  return (
    <div className="page">
      <header className="head wide">
        <h1>{t.nav.home}</h1>
      </header>
      <div className="home">
        <div className="stats">
          <Stat
            label={t.home.freeable}
            value={s ? size(s.freeableBytes) : c.phase.at === "scanning" ? t.cleanup.scanning : "—"}
            sub={s ? t.home.safePart(size(s.safe.bytes)) : ""}
            onClick={() => props.onGo("overview")}
          />
          <Stat
            label={t.health.memory}
            value={health ? size(health.memoryUsed) : "—"}
            sub={health && health.memoryTotal > 0 ? t.home.memoryOf(size(health.memoryTotal), Math.round((health.memoryUsed / health.memoryTotal) * 100)) : ""}
            onClick={() => props.onGo("health")}
          />
          <Stat
            label={t.privacy.security}
            value={securityValue}
            tone={security?.readable ? (troubles.length ? "warn" : "good") : undefined}
            sub={security?.readable && troubles.length > 0 ? t.home.notes(troubles.length) : ""}
            onClick={() => props.onGo("privacy")}
          />
          <Stat
            label={t.home.atStartup}
            value={startup ? t.cleanup.items(enabled) : "—"}
            sub={startup ? t.home.ofTotal(startup.length) : ""}
            onClick={() => props.onGo("health")}
          />
        </div>

        {notScanned && (
          <section className="box lead empty-scan" aria-labelledby="not-scanned">
            <div>
              <h2 id="not-scanned">{t.overview.notScanned}</h2>
              <p>{t.cleanup.idleText}</p>
            </div>
            <button
              className="primary"
              onClick={() => {
                care.start();
                props.onGo("overview");
              }}
            >
              {t.home.scanNow}
            </button>
          </section>
        )}

        {alerts.length > 0 && (
          <ul className="alerts" aria-label={t.home.alerts}>
            {alerts.map((a) => (
              <li key={a.text} className="alert">
                <span>{a.text}</span>
                <button className="link" onClick={() => props.onGo(a.go)}>
                  {t.nav[a.go]}
                </button>
              </li>
            ))}
          </ul>
        )}

        <div className="cards">
          {(d.disks?.length ?? 0) > 0 && (
            <ul className="box disks wide" aria-label={t.home.disks}>
              {d.disks!.map((x) => (
                <Disk
                  key={x.mount}
                  disk={x}
                  usage={d.usage[x.mount]}
                  canFree={totalBytes(c.items.filter((i) => diskOf(i, d.disks!) === x))}
                  onMap={() => props.onMap(x.mount)}
                />
              ))}
            </ul>
          )}

          <Card title={t.health.busiest} link={t.nav.health} onGo={() => props.onGo("health")}>
            {!health && <SkeletonRows label={t.health.loadingPrograms} rows={5} icon={24} action={null} />}
            {busiest.map((p) => (
              <div key={p.name} className="row">
                <AppIcon src={programIcons[p.name]} name={p.name} size={24} />
                <span>
                  <b>{p.name}</b>
                  <small>{t.home.cpuUse(p.cpu === null ? "—" : t.health.percent(Math.round(p.cpu)))}</small>
                </span>
                <em>{size(p.memory)}</em>
              </div>
            ))}
          </Card>

          <Card title={t.nav.apps} link={apps ? t.home.appCount(apps.length) : t.nav.apps} onGo={() => props.onGo("apps")}>
            {!apps && <SkeletonRows label={t.apps.loading} rows={5} icon={24} action={null} />}
            {biggest.map((a) => (
              <div key={a.id} className="row">
                <AppIcon src={appIcons[a.id]} name={a.name} size={24} />
                <span>
                  <h3 className="name">{a.name}</h3>
                  <small>{a.publisher}</small>
                </span>
                <em>{a.bytes === null ? "" : size(a.bytes)}</em>
              </div>
            ))}
          </Card>

          <Card title={t.nav.cleanup} link={t.nav.overview} onGo={() => props.onGo("overview")}>
            {c.groups.slice(0, 3).map((g) => (
              <div key={g.category} className="row">
                <CategoryTile category={g.category} size={24} />
                <span>
                  <b>{t.category[g.category].name}</b>
                  <small>{t.cleanup.items(g.items.length)}</small>
                </span>
                <em>{size(g.bytes)}</em>
              </div>
            ))}
            {c.phase.at === "idle" && <p className="note">{t.overview.notScanned}</p>}
            {c.phase.at !== "scanning" && c.phase.at !== "idle" && c.groups.length === 0 && (
              <p className="note">{t.cleanup.nothing}</p>
            )}
          </Card>

          <Card title={t.home.files} link={t.nav.large} onGo={() => props.onGo("large")}>
            <div className="row">
              <CategoryTile category="largeFile" size={24} />
              <span>
                <b>{s?.large ? t.home.largeCount(s.large.count) : t.nav.large}</b>
                <small>{s?.large ? t.home.largeLimit : t.care.notSearched}</small>
              </span>
              <em>{s?.large ? size(s.large.bytes) : ""}</em>
            </div>
            <div className="row">
              <CategoryTile category="duplicate" size={24} />
              <span>
                <b>{t.care.duplicates}</b>
                <small>{s?.duplicates ? t.files.waste(s.duplicates.count, size(s.duplicates.bytes)) : t.care.notSearched}</small>
              </span>
            </div>
            <div className="row">
              <CategoryTile category="leftover" size={24} />
              <span>
                <b>{t.apps.careRow}</b>
                <small>{s?.leftovers ? t.cleanup.items(s.leftovers.count) : t.care.notSearched}</small>
              </span>
            </div>
          </Card>

          <Card wide title={t.overview.lastMove} link={t.nav.history} onGo={() => props.onGo("history")}>
            {last ? (
              <div className="row last-move">
                <span>
                  <b>{date(last.startedAt)}</b>
                  <small>{t.files.movedItems(movedRecords(last).length)}</small>
                </span>
                <em>{size(movedRecords(last).reduce((n, r) => n + r.bytes, 0))}</em>
                <OperationActions op={last.id} canUndo={canUndo(last.records)} onChanged={() => setUndo((n) => n + 1)} />
              </div>
            ) : (
              <p className="note">{t.home.noMoves}</p>
            )}
          </Card>

        </div>
      </div>
    </div>
  );
}

function Stat(props: { label: string; value: string; sub: string; tone?: "good" | "warn"; onClick: () => void }) {
  return (
    <button className="box stat" onClick={props.onClick}>
      <small>{props.label}</small>
      <b data-tone={props.tone}>{props.value}</b>
      <small>{props.sub}</small>
    </button>
  );
}

function Card(props: { title: string; link: string; onGo: () => void; wide?: boolean; children: ReactNode }) {
  return (
    <section className={props.wide ? "box card wide" : "box card"} aria-label={props.title}>
      <div className="card-head">
        <h2>{props.title}</h2>
        {/* Aynı sayfaya giden başka bağlantılardan ayrılsın: ad, kartın adını da taşır. */}
        <button className="link" aria-label={`${props.link}: ${props.title}`} onClick={props.onGo}>
          {props.link}
          <ChevronRight size={14} aria-hidden="true" />
        </button>
      </div>
      {props.children}
    </section>
  );
}
