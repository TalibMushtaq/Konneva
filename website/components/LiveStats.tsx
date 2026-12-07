"use client";

import { useEffect, useState } from "react";

type Stats = {
  configured: boolean;
  active: number | null;
  devices: number | null;
  today: number | null;
};

/**
 * Public presence gauge. It hides itself until the KV/Upstash store is
 * attached, so a missing database never leaves a broken number on the page.
 */
export function LiveStats() {
  const [stats, setStats] = useState<Stats | null>(null);

  useEffect(() => {
    let active = true;

    const load = async () => {
      try {
        const response = await fetch("/api/stats", { cache: "no-store" });
        if (!response.ok) return;
        const data = (await response.json()) as Stats;
        if (active) setStats(data);
      } catch {
        // Counts are decorative; a network error must not affect downloads.
      }
    };

    void load();
    const timer = window.setInterval(load, 60_000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  if (!stats?.configured || stats.active === null || stats.devices === null) return null;

  return (
    <div className="live-stats" aria-live="polite" title="Anonymous install heartbeats, no credentials">
      <span className="live-stats-dot" />
      <span>
        <strong>{stats.active.toLocaleString()}</strong> active now
      </span>
      <span className="live-stats-sep" />
      <span>
        <strong>{stats.devices.toLocaleString()}</strong> devices counted
      </span>
    </div>
  );
}
