import { useEffect, useState } from "react";

interface CommitInputProps {
  value: string;
  onCommit: (value: string) => boolean;
  className?: string;
  placeholder?: string;
  ariaLabel?: string;
}

/** Input de texto que confirma al perder foco o con Enter y revierte si no se acepta. */
export function CommitInput({
  value,
  onCommit,
  className,
  placeholder,
  ariaLabel,
}: CommitInputProps) {
  const [draft, setDraft] = useState(value);

  useEffect(() => {
    setDraft(value);
  }, [value]);

  const commit = () => {
    const next = draft.trim();
    if (!next || next === value) {
      setDraft(value);
      return;
    }
    const accepted = onCommit(next);
    if (!accepted) setDraft(value);
  };

  return (
    <input
      className={className}
      placeholder={placeholder}
      aria-label={ariaLabel}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") event.currentTarget.blur();
        if (event.key === "Escape") {
          setDraft(value);
          event.currentTarget.blur();
        }
      }}
    />
  );
}
