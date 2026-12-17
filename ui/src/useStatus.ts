import { useCallback, useEffect, useState } from "react";
import { api } from "./api";
import type { SecurityStatus } from "./bindings/SecurityStatus";

const UNREADABLE: SecurityStatus = { items: [], readable: false, canOpen: false };

/** Kenar çubuğu rozetleri ve Ana Sayfa için: güvenlik durumu ve kalıntı sayısı.
 *  Güvenlik sorgusu pahalıdır; açılışta bir kez yapılır, ekranlar yenisini bildirir. */
export function useStatus(enabled: boolean) {
  const [security, setSecurity] = useState<SecurityStatus | null>(null);
  const [leftovers, setLeftovers] = useState<number | null>(null);

  useEffect(() => {
    if (!enabled) return;
    api.security().then(setSecurity, () => setSecurity(UNREADABLE));
    api.leftovers().then((l) => setLeftovers(l.items.length), () => {});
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
