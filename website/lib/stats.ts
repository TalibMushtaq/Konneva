/**
 * Tiny Upstash-compatible Redis client for the presence routes.
 *
 * Vercel injects `KV_REST_API_*` for its Upstash integration; the direct
 * Upstash names are supported too so the same code works in local tests.
 * Only server routes import this file, never the browser bundle.
 */
const REST_URL = process.env.KV_REST_API_URL ?? process.env.UPSTASH_REDIS_REST_URL;
const REST_TOKEN =
  process.env.KV_REST_API_TOKEN ?? process.env.UPSTASH_REDIS_REST_TOKEN;

export type RedisCommand = (string | number)[];

/** True when a KV/Upstash store has been attached to the project. */
export function statsConfigured(): boolean {
  return Boolean(REST_URL && REST_TOKEN);
}

/**
 * Sends commands in one round trip. Returns `null` instead of throwing so a
 * temporary Redis outage can never break the download pages or the app.
 */
export async function redisPipeline(
  commands: RedisCommand[],
): Promise<(string | number | null)[] | null> {
  if (!REST_URL || !REST_TOKEN) return null;

  try {
    const response = await fetch(`${REST_URL.replace(/\/$/, "")}/pipeline`, {
      method: "POST",
      headers: {
        Authorization: `Bearer ${REST_TOKEN}`,
        "Content-Type": "application/json",
      },
      body: JSON.stringify(commands),
      cache: "no-store",
      signal: AbortSignal.timeout(4000),
    });
    if (!response.ok) return null;

    const body = (await response.json()) as { result?: unknown }[];
    if (!Array.isArray(body)) return null;

    return body.map((entry) =>
      typeof entry?.result === "string" || typeof entry?.result === "number"
        ? entry.result
        : null,
    );
  } catch {
    return null;
  }
}

export const ACTIVE_WINDOW_MS = 12 * 60 * 1000;

/** Active window shared by the presence writer and the public stats route. */
export function activeCutoff(now = Date.now()): number {
  return now - ACTIVE_WINDOW_MS;
}

/** UTC day key keeps the "today" gauge stable across time zones. */
export function dayKey(now = Date.now()): string {
  return new Date(now).toISOString().slice(0, 10);
}
