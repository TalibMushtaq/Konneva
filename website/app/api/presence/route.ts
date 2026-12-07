import { createHash } from "node:crypto";
import { NextResponse } from "next/server";
import {
  ACTIVE_WINDOW_MS,
  dayKey,
  redisPipeline,
  statsConfigured,
  type RedisCommand,
} from "@/lib/stats";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

const MAX_BODY_BYTES = 1024;
const PLATFORMS = new Set(["windows", "linux", "android"]);
const ID_PATTERN = /^[A-Za-z0-9_-]{16,64}$/;
const RATE_LIMIT_PER_MINUTE = 40;

type PresenceBody = {
  installId?: unknown;
  platform?: unknown;
  version?: unknown;
  active?: unknown;
};

/** Hash the random install ID before storage; no raw client ID is persisted. */
function memberFor(installId: string): string {
  const pepper = process.env.KONNEVA_STATS_PEPPER ?? "konneva-presence-v1";
  return createHash("sha256")
    .update(pepper)
    .update(":")
    .update(installId)
    .digest("hex")
    .slice(0, 32);
}

/** Short-lived hashed IP rate limit; the address itself is never stored. */
function rateKey(request: Request): string {
  const forwarded = request.headers.get("x-forwarded-for")?.split(",")[0]?.trim();
  const ip = forwarded || request.headers.get("x-real-ip") || "unknown";
  const pepper = process.env.KONNEVA_STATS_PEPPER ?? "konneva-presence-v1";
  return createHash("sha256").update(pepper).update(":ip:").update(ip).digest("hex").slice(0, 24);
}

async function readBody(request: Request): Promise<PresenceBody | null> {
  const raw = await request.text();
  if (raw.length > MAX_BODY_BYTES) return null;
  try {
    const parsed = JSON.parse(raw) as unknown;
    return parsed && typeof parsed === "object" ? (parsed as PresenceBody) : null;
  } catch {
    return null;
  }
}

export async function POST(request: Request) {
  // Without a store the app keeps working; the heartbeat is simply ignored.
  if (!statsConfigured()) {
    return NextResponse.json({ ok: true, counted: false });
  }

  const body = await readBody(request);
  if (!body) return NextResponse.json({ ok: false, error: "invalid JSON" }, { status: 400 });

  const installId = typeof body.installId === "string" ? body.installId : "";
  if (!ID_PATTERN.test(installId)) {
    return NextResponse.json({ ok: false, error: "invalid installId" }, { status: 400 });
  }

  const platform =
    typeof body.platform === "string" && PLATFORMS.has(body.platform)
      ? body.platform
      : "unknown";
  // Version is validated even though only counts are stored today; it keeps
  // future per-version gauges compatible with existing clients.
  if (body.version !== undefined && typeof body.version !== "string") {
    return NextResponse.json({ ok: false, error: "invalid version" }, { status: 400 });
  }
  const member = memberFor(installId);
  const now = Date.now();

  const limitKey = `konneva:rl:${rateKey(request)}`;
  const limit = await redisPipeline([
    ["INCR", limitKey],
    ["EXPIRE", limitKey, 60],
  ]);
  if (limit && typeof limit[0] === "number" && limit[0] > RATE_LIMIT_PER_MINUTE) {
    return NextResponse.json({ ok: false, error: "rate limited" }, { status: 429 });
  }

  // An explicit stop/opt-out removes the device from the live gauge at once.
  if (body.active === false) {
    await redisPipeline([["ZREM", "konneva:active", member]]);
    return NextResponse.json({ ok: true, counted: false });
  }

  const commands: RedisCommand[] = [
    ["ZADD", "konneva:active", now, member],
    ["ZREMRANGEBYSCORE", "konneva:active", 0, now - ACTIVE_WINDOW_MS],
    ["SADD", "konneva:installs", member],
    ["SADD", `konneva:installs:${platform}`, member],
    ["SADD", `konneva:today:${dayKey(now)}`, member],
    ["EXPIRE", `konneva:today:${dayKey(now)}`, 8 * 24 * 60 * 60],
  ];

  const result = await redisPipeline(commands);
  return NextResponse.json({ ok: Boolean(result), counted: Boolean(result) });
}
