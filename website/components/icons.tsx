import type { ReactNode } from "react";

/**
 * Inline icons keep the site dependency-free and inherit the current text
 * colour, so they follow the light/dark theme without extra assets.
 */
type IconProps = { className?: string };

export function ArrowRight({ className }: IconProps) {
  return (
    <svg className={className} viewBox="0 0 24 24" aria-hidden="true">
      <path d="M5 12h14M13 6l6 6-6 6" />
    </svg>
  );
}

export function ArrowUpRight({ className }: IconProps) {
  return (
    <svg className={className} viewBox="0 0 24 24" aria-hidden="true">
      <path d="M7 17L17 7M9 7h8v8" />
    </svg>
  );
}

export function WindowsGlyph() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 5.5l7-1v7H4zM13 4.2l7-1v7.3h-7zM4 13.5h7v7l-7-1zM13 13.5h7v7.3l-7-1z" />
    </svg>
  );
}

export function LinuxGlyph() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M7 9a5 5 0 0110 0c0 2.2.8 3.4 1.5 4.6.8 1.2.3 2.9-1.1 3.3-1.3.4-2.3 1.6-4.4 1.6s-3.1-1.2-4.4-1.6c-1.4-.4-1.9-2.1-1.1-3.3C8.2 12.4 7 11.2 7 9z" />
      <path d="M10 8.5h.01M14 8.5h.01M10.5 12c1 .7 2 .7 3 0" />
    </svg>
  );
}

export function AndroidGlyph() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M6 10a6 6 0 0112 0v6a2 2 0 01-2 2H8a2 2 0 01-2-2v-6z" />
      <path d="M8.5 10h7M8 6L6.5 4M16 6l1.5-2M9.5 14h.01M14.5 14h.01" />
    </svg>
  );
}

/** Shared step heading used by the guides and the home quick start. */
export function GuideStep({
  number,
  title,
  children,
}: {
  number: string;
  title: string;
  children: ReactNode;
}) {
  return (
    <li>
      <span className="step-number">{number}</span>
      <h3>{title}</h3>
      {children}
    </li>
  );
}
