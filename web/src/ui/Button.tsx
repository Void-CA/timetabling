import type { ButtonHTMLAttributes } from "react";
import { cx } from "./cx";

type ButtonVariant =
  | "primary"
  | "outline"
  | "ghost"
  | "soft"
  | "danger"
  | "ghostDanger"
  | "action";

type ButtonSize = "xs" | "sm" | "md" | "icon" | "iconSm";

const VARIANTS: Record<ButtonVariant, string> = {
  primary: "bg-brand-700 text-white shadow-sm hover:bg-brand-800 active:bg-brand-900",
  outline:
    "border border-line bg-surface text-ink-muted hover:border-brand-600 hover:text-brand-800",
  ghost: "text-ink-muted hover:bg-brand-50 hover:text-brand-800",
  soft: "border border-brand-200 bg-brand-50 text-brand-800 hover:border-brand-600 hover:bg-brand-100",
  danger: "border border-danger-line bg-surface text-danger hover:bg-danger-bg",
  ghostDanger: "text-ink-faint hover:bg-danger-bg hover:text-danger",
  action: "text-brand-700 hover:bg-brand-50 hover:text-brand-800",
};

const SIZES: Record<ButtonSize, string> = {
  xs: "h-7 gap-1 rounded-md px-2 text-[11px]",
  sm: "h-8 gap-1.5 rounded-lg px-3 text-xs",
  md: "h-9 gap-1.5 rounded-lg px-3.5 text-sm",
  icon: "size-8 rounded-lg",
  iconSm: "size-7 rounded-md",
};

const BASE =
  "inline-flex shrink-0 cursor-pointer items-center justify-center font-semibold transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-45";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

export function Button({
  variant = "outline",
  size = "sm",
  type = "button",
  className,
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cx(BASE, VARIANTS[variant], SIZES[size], className)}
      {...props}
    />
  );
}
