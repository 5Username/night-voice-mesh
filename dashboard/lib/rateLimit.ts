// Rate limiter — prefers Vercel KV when configured.

const WINDOW_SEC = 60;
const MAX_REQUESTS = 60;

async function getKv() {
  try {
    if (process.env.KV_REST_API_URL && process.env.KV_REST_API_TOKEN) {
      const { kv } = await import("@vercel/kv");
      return kv;
    }
  } catch {}
  return null;
}

// Process-local fallback
const mem = new Map<string, { count: number; resetAt: number }>();

export async function checkRateLimit(key: string): Promise<{ ok: boolean; remaining: number }> {
  const kv = await getKv();
  const now = Date.now();

  if (kv) {
    const rk = `nvm:rl:${key}`;
    const count = await kv.incr(rk);
    if (count === 1) {
      await kv.expire(rk, WINDOW_SEC);
    }
    const remaining = Math.max(0, MAX_REQUESTS - count);
    return { ok: count <= MAX_REQUESTS, remaining };
  }

  // Memory fallback
  let entry = mem.get(key);
  if (!entry || entry.resetAt <= now) {
    entry = { count: 0, resetAt: now + WINDOW_SEC * 1000 };
    mem.set(key, entry);
  }
  entry.count += 1;
  const remaining = Math.max(0, MAX_REQUESTS - entry.count);
  return { ok: entry.count <= MAX_REQUESTS, remaining };
}
