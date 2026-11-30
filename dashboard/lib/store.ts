// Event store — prefers Vercel KV when configured, falls back to memory.
// Metadata only.

export type EventRecord = {
  id: string;
  node_id: string;
  class: string;
  confidence: number;
  timestamp: number;
  feature_summary?: number[];
  received_at: number;
  source_ip_hash?: string;
  lat?: number;
  lon?: number;
};

const g = globalThis as unknown as { __nvm_events?: EventRecord[] };
if (!g.__nvm_events) g.__nvm_events = [];

async function getKv() {
  try {
    // Optional dependency — only used when KV env vars are present
    if (process.env.KV_REST_API_URL && process.env.KV_REST_API_TOKEN) {
      const { kv } = await import("@vercel/kv");
      return kv;
    }
  } catch {
    // package not installed or not configured
  }
  return null;
}

export async function insertEvent(rec: EventRecord): Promise<void> {
  const kv = await getKv();
  if (kv) {
    const key = `nvm:event:${rec.id}`;
    await kv.set(key, JSON.stringify(rec), { ex: 60 * 60 * 24 * 30 }); // 30 days
    await kv.lpush("nvm:events", rec.id);
    await kv.ltrim("nvm:events", 0, 999); // keep last 1000 ids
    return;
  }
  // Fallback
  g.__nvm_events!.push(rec);
  if (g.__nvm_events!.length > 1000) {
    g.__nvm_events!.splice(0, g.__nvm_events!.length - 1000);
  }
}

export async function listEvents(limit: number = 50): Promise<EventRecord[]> {
  const kv = await getKv();
  if (kv) {
    const ids = (await kv.lrange("nvm:events", 0, limit - 1)) as string[];
    const out: EventRecord[] = [];
    for (const id of ids) {
      const raw = await kv.get<string>(`nvm:event:${id}`);
      if (raw) {
        try {
          out.push(typeof raw === "string" ? JSON.parse(raw) : (raw as EventRecord));
        } catch {
          /* skip bad */
        }
      }
    }
    return out;
  }
  const all = g.__nvm_events || [];
  return [...all].sort((a, b) => b.received_at - a.received_at).slice(0, limit);
}
