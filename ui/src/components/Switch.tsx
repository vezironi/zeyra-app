/** Aç/kapa düğmesi; keyra-app'teki düğmenin karşılığı. Boşluk ve Enter ile de değişir. */
/** `busy`: istek sürüyor; tıklama yok sayılır ama düğme odaklanabilir kalır. */
export function Switch(props: {
  checked: boolean;
  disabled?: boolean;
  busy?: boolean;
  label: string;
  onChange: (v: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      className="switch"
      aria-checked={props.checked}
      aria-label={props.label}
      disabled={props.disabled}
      aria-busy={props.busy || undefined}
      onClick={() => {
        if (!props.busy) props.onChange(!props.checked);
      }}
    >
      <i />
    </button>
  );
}
