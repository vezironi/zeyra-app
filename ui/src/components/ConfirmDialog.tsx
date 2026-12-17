import { useEffect, useId, useRef, type ReactNode } from "react";

/** Açıkken DOM'da olan modal. Esc, `onCancel` ile aynıdır. */
export function Dialog(props: { title: string; onCancel: () => void; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => {
    const d = ref.current!;
    if (!d.open) d.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      aria-labelledby={id}
      onCancel={(e) => {
        e.preventDefault();
        props.onCancel();
      }}
    >
      <h2 id={id}>{props.title}</h2>
      {props.children}
    </dialog>
  );
}

export function ConfirmDialog(props: {
  title: string;
  text: string;
  /** Seçilen yerin yolu. */
  path?: string;
  warnings?: string[];
  cancel: string;
  confirm: string;
  /** Geri alınamayan işlem. */
  danger?: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  // Çift tıklamanın ikincisi, pencere kapanmadan gelebilir.
  const used = useRef(false);
  return (
    <Dialog title={props.title} onCancel={props.onCancel}>
      {props.path && <p className="path">{props.path}</p>}
      {props.warnings?.map((w) => (
        <p key={w} className="notice">
          {w}
        </p>
      ))}
      <p>{props.text}</p>
      <div className="buttons end">
        <button className="plain" autoFocus onClick={props.onCancel}>
          {props.cancel}
        </button>
        <button
          className={props.danger ? "danger" : "primary"}
          onClick={() => {
            if (used.current) return;
            used.current = true;
            props.onConfirm();
          }}
        >
          {props.confirm}
        </button>
      </div>
    </Dialog>
  );
}
