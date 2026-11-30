// Audit log — prefers Vercel KV list when configured.

export type AuditEvent = {
  ts: number;
  action: string;
  keyHash?: string;
  ipHash?: string;
  status: number;
  detail?: string;
};

async function getKv() {
  try {
    if (process.env.KV_REST_API_URL && process.env.KV_REST_API_TOKEN) {
      const { kv } = await import("@vercel/kv");
      return kv;
    }
  } catch {}
  return null;
}

const mem: AuditEvent[] = [];

export async function audit(ev: Omit<AuditEvent, "ts">) {
  const full: AuditEvent = { ...ev, ts: Date.now() };
  console.log(JSON.stringify({ type: "nvm_audit", ...full }));

  const kv = await getKv();
  if (kv) {
    await kv.lpush("nvm:audit", JSON.stringify(full));
    await kv.ltrim("nvm:audit", 0, 499);
    return;
  }

  mem.push(full);
  if (mem.length > 500) mem.splice(0, mem.length - 500);
}

export async function recentAudit(limit = 50): Promise<AuditEvent[]> {
  const kv = await getKv();
  if (kv) {
    const raw = (await kv.lrange("nvm:audit", 0, limit - 1)) as string[];
    return raw.map((r) => {
      try {
        return typeof r === "string" ? JSON.parse(r) : r;
      } catch {
        return null;
      }
    }).filter(Boolean) as AuditEvent[];
  }
  return mem.slice(-limit).reverse();
}
