import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import type { SecurityStatus } from "./bindings/SecurityStatus";

const UNREADABLE: SecurityStatus = { items: [], readable: false, canOpen: false };

/** Kenar çubuğu rozetleri ve Ana Sayfa için: güvenlik durumu ve kalıntı sayısı.
 *  Güvenlik sorgusu pahalıdır; açılışta bir kez yapılır, ekranlar yenisini bildirir. */
export function useStatus(enabled: boolean, scanOnStart = true) {
  const [security, setSecurity] = useState<SecurityStatus | null>(null);
  const [leftovers, setLeftovers] = useState<number | null>(null);
  // Yalnızca açılış anındaki değer; ayar sonradan değişince güvenlik sorgusu yeniden çalışmasın.
  const scanAtStart = useRef(scanOnStart);
  scanAtStart.current = scanOnStart;

  useEffect(() => {
    if (!enabled) return;
    api.security().then(setSecurity, () => setSecurity(UNREADABLE));
    // Kalıntı araması diski okur; "Açılışta tara" kapalıysa açılışta yapılmaz.
    if (scanAtStart.current) api.leftovers().then((l) => setLeftovers(l.items.length), () => {});
  }, [enabled]);

  const level =
    security?.items.some((i) => i.level === "problem")
      ? "problem"
      : security?.items.some((i) => i.level === "warning")
        ? "warning"
        : undefined;

  return {
    security,
    badges: { apps: leftovers ?? undefined, privacy: level } as Badges,
    onSecurity: useCallback((s: SecurityStatus) => setSecurity(s), []),
    onLeftovers: useCallback((n: number) => setLeftovers(n), []),
  };
}

export type Badges = { apps?: number; privacy?: "warning" | "problem" };
