import { Check, ChevronDown } from "lucide-react";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";

type Option = { value: string; label: string };

/** Sistem menüsü yerine kendi seçim menümüz; klavye davranışı yerel olanla aynıdır. */
export function Select(props: { label: string; value: string; options: Option[]; onChange: (v: string) => void }) {
  const { options } = props;
  const id = useId();
  const root = useRef<HTMLDivElement>(null);
  const current = Math.max(0, options.findIndex((o) => o.value === props.value));
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(current);

  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("pointerdown", outside);
    return () => document.removeEventListener("pointerdown", outside);
  }, [open]);

  function show(at = current) {
    setActive(at);
    setOpen(true);
  }
  function pick(i: number) {
    setOpen(false);
    if (i !== current) props.onChange(options[i]!.value);
  }

  function onKeyDown(e: KeyboardEvent) {
    const last = options.length - 1;
    const letter = e.key.length === 1 && e.key !== " " ? e.key.toLocaleLowerCase() : null;
    if (letter) {
      const i = options.findIndex((o) => o.label.toLocaleLowerCase().startsWith(letter));
      if (i >= 0) show(i);
    } else if (!open) {
      if (!["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) return;
      show();
    } else if (e.key === "ArrowDown") setActive(Math.min(last, active + 1));
    else if (e.key === "ArrowUp") setActive(Math.max(0, active - 1));
    else if (e.key === "Home") setActive(0);
    else if (e.key === "End") setActive(last);
    else if (e.key === "Enter" || e.key === " ") pick(active);
    else if (e.key === "Escape") setOpen(false);
    else {
      if (e.key === "Tab") setOpen(false);
      return;
    }
    e.preventDefault();
  }

  return (
    <div className="select" ref={root}>
      <button
        type="button"
        role="combobox"
        aria-label={props.label}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={`${id}-list`}
        aria-activedescendant={open ? `${id}-${active}` : undefined}
        onClick={() => (open ? setOpen(false) : show())}
        onKeyDown={onKeyDown}
      >
        {options[current]!.label}
        <ChevronDown size={16} aria-hidden="true" />
      </button>
      {open && (
        <ul id={`${id}-list`} role="listbox" aria-label={props.label}>
          {options.map((o, i) => (
            <li
              key={o.value}
              id={`${id}-${i}`}
              role="option"
              aria-selected={i === current}
              data-active={i === active || undefined}
              onPointerEnter={() => setActive(i)}
              onClick={() => pick(i)}
            >
              {o.label}
              {i === current && <Check size={15} aria-hidden="true" />}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
