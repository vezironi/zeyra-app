import { FolderOpen } from "lucide-react";
import type { FileView } from "../bindings/FileView";
import { useI18n } from "../i18n";
import { ReadProgress, type Progress } from "./ReadProgress";
import { KindTile } from "./Tile";

export function FileRow(props: {
  file: FileView;
  checked: boolean;
  disabled: boolean;
  onCheck: (on: boolean) => void;
  onReveal: () => void;
  /** Dosyanın diski; birden çok diske yayılan listede gösterilir. */
  disk?: string;
}) {
  const { t, size, day } = useI18n();
  const { file } = props;
  return (
    <li>
      <label aria-label={file.name}>
        <input
          type="checkbox"
          checked={props.checked}
          disabled={props.disabled}
          onChange={(e) => props.onCheck(e.target.checked)}
        />
        <KindTile kind={file.kind} size={30} />
        <span>
          <span>
            {file.name}
            {props.disk && <span className="file-disk">{props.disk}</span>}
          </span>
          <small>{file.folder}</small>
        </span>
      </label>
      <small>{day(file.modified)}</small>
      <em>{size(file.bytes)}</em>
      <button className="icon" aria-label={`${t.cleanup.reveal}: ${file.name}`} onClick={props.onReveal}>
        <FolderOpen size={16} aria-hidden="true" />
      </button>
    </li>
  );
}

/** Seçimin toplamı ve taşıma düğmesi. */
export function SelectionBar(props: { count: number; bytes: number; disabled: boolean; onMove: () => void }) {
  const { t, size } = useI18n();
  return (
    <footer className="bar-bottom">
      <span role="status">
        {t.cleanup.selected} {props.count > 0 && <span>{t.cleanup.items(props.count)},</span>} <b>{size(props.bytes)}</b>
      </span>
      <button className="primary" disabled={props.disabled} onClick={props.onMove}>
        {t.cleanup.move}
      </button>
    </footer>
  );
}

/** Dizin hazır değilken gösterilen bekleme kutusu. */
export function Reading({ progress }: { progress?: Progress }) {
  const { t } = useI18n();
  const started = progress && (progress.files > 0 || progress.bytes > 0);
  return (
    <div className="box waiting" role="status">
      <i className="spinner" aria-hidden="true" />
      <b>{t.files.reading}</b>
      <p>{t.files.readingText}</p>
      {started && <ReadProgress {...progress} />}
    </div>
  );
}
