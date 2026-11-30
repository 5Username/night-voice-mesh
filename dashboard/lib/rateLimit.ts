// Simple fixed-window rate limiter (per API key / IP hash).
// For production consider Upstash Ratelimit or Vercel KV-backed sliding window.

type Entry = { count: number; resetAt: number };

const g = globalThis as unknown as { __nvm_rl?: Map<string, Entry> };
if (!g.__nvm_rl) g.__nvm_rl = new Map();

const WINDOW_MS = 60_000;
const MAX_REQUESTS = 60; // scaffold default

export function checkRateLimit(key: string): { ok: boolean; remaining: number } {
  const now = Date.now();
  let entry = g.__nvm_rl!.get(key);
  if (!entry || entry.resetAt <= now) {
    entry = { count: 0, resetAt: now + WINDOW_MS };
    g.__nvm_rl!.set(key, entry);
  }
  entry.count += 1;
  const remaining = Math.max(0, MAX_REQUESTS - entry.count);
  return { ok: entry.count <= MAX_REQUESTS, remaining };
}
