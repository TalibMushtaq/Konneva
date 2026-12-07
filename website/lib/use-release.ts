"use client";

import { useEffect, useState } from "react";
import { fallbackRelease, fetchLatestRelease, type ReleaseInfo } from "@/lib/releases";

/**
 * Shared client-side release lookup. Keeping it in one hook means the landing
 * page and every platform guide show the same version and download URLs, and
 * each page queries GitHub only once instead of once per install card.
 */
export function useRelease() {
  const [release, setRelease] = useState<ReleaseInfo>(fallbackRelease);
  const [loading, setLoading] = useState(true);
  const [stale, setStale] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    let active = true;

    fetchLatestRelease(controller.signal)
      .then((info) => {
        if (!active) return;
        setRelease(info);
        setStale(info.source === "fallback");
      })
      .catch(() => {
        if (active) setStale(true);
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
      controller.abort();
    };
  }, []);

  const refresh = async () => {
    setLoading(true);
    setStale(false);
    try {
      const info = await fetchLatestRelease();
      setRelease(info);
      setStale(info.source === "fallback");
    } catch {
      setStale(true);
    } finally {
      setLoading(false);
    }
  };

  return { release, loading, stale, refresh };
}
