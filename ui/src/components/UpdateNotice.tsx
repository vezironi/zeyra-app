import { X } from "lucide-react";
import { useI18n } from "../i18n";
import { openLink, RELEASES_URL } from "../updater";
import type { UpdateApi } from "../useUpdate";

/** Sağ altta güncelleme bildirimi; geri al bildirimiyle çakışmaz. */
export function UpdateNotice({ u }: { u: UpdateApi }) {
  const s = u.state;
  return (
    <div className="toast-slot" role="status">
      {s.at !== "none" && <Notice u={u} />}
    </div>
  );
}

function Notice({ u }: { u: UpdateApi }) {
  const { t } = useI18n();
  const s = u.state;
  if (s.at === "none") return null;
  return (
    <div className="toast update" role="group" aria-label={t.update.label} data-at={s.at}>
      <span>
        <b>
          {s.at === "found" && t.update.ready(s.update.version)}
          {s.at === "installing" && t.update.installing(s.update.version)}
          {s.at === "failed" && t.update.failed}
        </b>
        {s.at === "failed" && <small>{s.error}</small>}
      </span>
      {s.at === "found" && (
        <button className="plain" onClick={() => void u.install(s.update)}>
          {t.update.install}
        </button>
      )}
      {s.at === "failed" && (
        <button className="plain" onClick={() => void openLink(RELEASES_URL)}>
          {t.update.download}
        </button>
      )}
      {s.at !== "installing" && (
        <button className="icon" aria-label={t.window.close} onClick={u.dismiss}>
          <X size={14} />
        </button>
      )}
    </div>
  );
}
