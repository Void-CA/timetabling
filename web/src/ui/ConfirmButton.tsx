import { useEffect, useState, type ComponentProps } from "react";
import { Button } from "./Button";

interface ConfirmButtonProps extends Omit<ComponentProps<typeof Button>, "onClick"> {
  onConfirm: () => void;
  confirmTitle?: string;
  confirmMessage: string;
  confirmLabel?: string;
  cancelLabel?: string;
}

/**
 * Botón que pide confirmación en un diálogo modal antes de ejecutar una acción
 * destructiva. Reutiliza el mismo lenguaje visual de `Button`.
 */
export function ConfirmButton({
  onConfirm,
  confirmTitle = "Confirmar acción",
  confirmMessage,
  confirmLabel = "Confirmar",
  cancelLabel = "Cancelar",
  children,
  ...buttonProps
}: ConfirmButtonProps) {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open]);

  return (
    <>
      <Button {...buttonProps} onClick={() => setOpen(true)}>
        {children}
      </Button>
      {open ? (
        <div
          className="fixed inset-0 z-50 grid place-items-center bg-ink/30 p-4 backdrop-blur-[1px]"
          role="presentation"
          onMouseDown={(event) => {
            if (event.target === event.currentTarget) setOpen(false);
          }}
        >
          <div
            role="dialog"
            aria-modal="true"
            aria-label={confirmTitle}
            className="grid w-full max-w-sm gap-3 rounded-2xl border border-line bg-surface p-5 shadow-raised"
          >
            <h3 className="text-base font-semibold tracking-tight text-ink">{confirmTitle}</h3>
            <p className="text-[13px] leading-relaxed text-ink-muted">{confirmMessage}</p>
            <div className="flex justify-end gap-2 pt-1">
              <Button variant="outline" size="sm" onClick={() => setOpen(false)}>
                {cancelLabel}
              </Button>
              <Button
                variant="danger"
                size="sm"
                onClick={() => {
                  setOpen(false);
                  onConfirm();
                }}
              >
                {confirmLabel}
              </Button>
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}
