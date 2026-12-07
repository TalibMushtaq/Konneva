import { ArrowRight } from "./icons";

type Platform = "windows" | "linux" | "android";

const PLATFORMS: { id: Platform; name: string; meta: string; href: string }[] = [
  { id: "windows", name: "Windows 11", meta: "Per-user .exe · tray widget", href: "/windows" },
  { id: "linux", name: "Omarchy / Arch", meta: "Direct pacman package", href: "/linux" },
  { id: "android", name: "Android", meta: "Pilot APK · foreground service", href: "/android" },
];

/** Cross-links the guides so visitors can switch platform without going back. */
export function PlatformSwitch({ current }: { current: Platform }) {
  return (
    <section className="guide-next" aria-labelledby="next-title">
      <p className="eyebrow">Other platforms</p>
      <h2 id="next-title">Konneva on another device.</h2>
      <div className="guide-next-grid">
        {PLATFORMS.filter((platform) => platform.id !== current).map((platform) => (
          <a key={platform.id} className="guide-next-card" href={platform.href}>
            <span>
              <strong>{platform.name}</strong>
              <small>{platform.meta}</small>
            </span>
            <ArrowRight />
          </a>
        ))}
      </div>
    </section>
  );
}
