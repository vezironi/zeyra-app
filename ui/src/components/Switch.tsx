/** Aç/kapa düğmesi; keyra-app'teki düğmenin karşılığı. Boşluk ve Enter ile de değişir. */
export function Switch(props: { checked: boolean; disabled?: boolean; label: string; onChange: (v: boolean) => void }) {
  return (
    <button
      type="button"
      role="switch"
      className="switch"
      aria-checked={props.checked}
      aria-label={props.label}
      disabled={props.disabled}
      onClick={() => props.onChange(!props.checked)}
    >
      <i />
    </button>
  );
}
