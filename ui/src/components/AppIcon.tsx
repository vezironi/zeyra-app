/** Uygulamanın kendi simgesi; yoksa adının ilk harfiyle renkli kare. */
export function AppIcon({ src, name, size = 30 }: { src: string | null | undefined; name: string; size?: number }) {
  if (src) return <img className="appicon" src={src} alt="" width={size} height={size} data-icon={size} />;
  const letter = [...name.trim()][0]?.toLocaleUpperCase() ?? "?";
  // Aynı ad hep aynı rengi alır.
  const hue = [...name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 7);
  return (
    <span className="appicon letter" data-icon={size} style={{ width: size, height: size, background: `hsl(${hue} 55% 52%)` }} aria-hidden="true">
      {letter}
    </span>
  );
}
