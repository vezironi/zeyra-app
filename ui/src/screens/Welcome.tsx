import { useI18n } from "../i18n";

export function Welcome({ onStart }: { onStart: () => void }) {
  const { t } = useI18n();
  const list = (title: string, lines: string[]) => (
    <section>
      <h2>{title}</h2>
      <ul>
        {lines.map((l) => (
          <li key={l}>{l}</li>
        ))}
      </ul>
    </section>
  );
  return (
    <main className="welcome">
      <h1>{t.welcome.title}</h1>
      <div>
        {list(t.welcome.does, t.welcome.doesList)}
        {list(t.welcome.doesnt, t.welcome.doesntList)}
      </div>
      <button className="primary" onClick={onStart}>
        {t.welcome.start}
      </button>
    </main>
  );
}
