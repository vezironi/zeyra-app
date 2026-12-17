import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { useI18n } from "../i18n";

/** Sistem başlığının yerine geçer; boş yerinden sürüklenir, çift tıklayınca büyür. */
export function Titlebar() {
  const { t } = useI18n();
  return (
    <div className="titlebar" data-tauri-drag-region>
      <span data-tauri-drag-region>Zeyra</span>
      <button aria-label={t.window.minimize} onClick={() => void getCurrentWindow().minimize()}>
        <Minus size={15} aria-hidden="true" />
      </button>
      <button aria-label={t.window.maximize} onClick={() => void getCurrentWindow().toggleMaximize()}>
        <Square size={12} aria-hidden="true" />
      </button>
      <button className="close" aria-label={t.window.close} onClick={() => void getCurrentWindow().close()}>
        <X size={16} aria-hidden="true" />
      </button>
    </div>
  );
}
