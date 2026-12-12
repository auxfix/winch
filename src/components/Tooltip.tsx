import type { ReactElement } from "react";

// CSS-only tooltip (U-6): no animation loops — the bubble shows on hover
// and keyboard focus, hides otherwise. The wrapped button carries its own
// aria-label with the same text.
export default function Tooltip({
  label,
  children,
}: {
  label: string;
  children: ReactElement;
}) {
  return (
    <span className="tip-wrap">
      {children}
      <span role="tooltip" className="tip">
        {label}
      </span>
    </span>
  );
}
