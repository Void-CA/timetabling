import { useEffect, useRef, useState, type InputHTMLAttributes } from "react";

interface NumberInputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "onChange" | "type"> {
  value: number;
  onValueChange: (value: number) => void;
  min?: number;
  max?: number;
}

/**
 * Input numérico que no corrompe el estado al vaciarse mientras se escribe.
 * Mantiene un borrador local del texto y solo emite valores válidos.
 */
export function NumberInput({
  value,
  onValueChange,
  min,
  max,
  onFocus,
  onBlur,
  ...props
}: NumberInputProps) {
  const [text, setText] = useState(String(value));
  const focused = useRef(false);

  useEffect(() => {
    if (!focused.current) setText(String(value));
  }, [value]);

  const isValid = (parsed: number) =>
    Number.isFinite(parsed) &&
    (min === undefined || parsed >= min) &&
    (max === undefined || parsed <= max);

  return (
    <input
      {...props}
      type="number"
      min={min}
      max={max}
      value={text}
      onFocus={(event) => {
        focused.current = true;
        onFocus?.(event);
      }}
      onChange={(event) => {
        const raw = event.target.value;
        setText(raw);
        if (raw.trim() === "") return;
        const parsed = Number(raw);
        if (isValid(parsed) && parsed !== value) onValueChange(parsed);
      }}
      onBlur={(event) => {
        focused.current = false;
        const parsed = Number(text);
        if (text.trim() === "" || !isValid(parsed)) {
          setText(String(value));
        } else if (parsed !== value) {
          onValueChange(parsed);
        }
        onBlur?.(event);
      }}
    />
  );
}
