import { NextResponse } from "next/server";
import {
  ACTIVE_WINDOW_MS,
  dayKey,
  redisPipeline,
  statsConfigured,
} from "@/lib/stats";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

export async function GET() {
  if (!statsConfigured()) {
    return NextResponse.json(
      { configured: false, active: null, devices: null, today: null },
      { headers: { "Cache-Control": "no-store" } },
    );
  }

  const now = Date.now();
  const result = await redisPipeline([
    ["ZREMRANGEBYSCORE", "konneva:active", 0, now - ACTIVE_WINDOW_MS],
    ["ZCARD", "konneva:active"],
    ["SCARD", "konneva:installs"],
    ["SCARD", `konneva:today:${dayKey(now)}`],
  ]);

  if (!result) {
    return NextResponse.json(
      { configured: true, active: null, devices: null, today: null },
      { headers: { "Cache-Control": "no-store" } },
    );
  }

  const active = typeof result[1] === "number" ? result[1] : 0;
  const devices = typeof result[2] === "number" ? result[2] : 0;
  const today = typeof result[3] === "number" ? result[3] : 0;

  return NextResponse.json(
    { configured: true, active, devices, today, updatedAt: new Date(now).toISOString() },
    { headers: { "Cache-Control": "public, s-maxage=30, stale-while-revalidate=60" } },
  );
}
