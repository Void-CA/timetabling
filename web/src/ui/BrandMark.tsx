interface BrandMarkProps {
  className?: string;
}

export function BrandMark({ className = "size-5" }: BrandMarkProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      aria-hidden="true"
    >
      <rect
        x="3.5"
        y="4.25"
        width="1.75"
        height="15.5"
        rx="0.875"
        fill="currentColor"
        opacity="0.45"
      />
      <rect x="8" y="4.25" width="12" height="3.5" rx="1.75" fill="currentColor" />
      <rect x="11" y="10.25" width="9" height="3.5" rx="1.75" fill="currentColor" />
      <rect x="8" y="16.25" width="8" height="3.5" rx="1.75" fill="currentColor" />
    </svg>
  );
}
