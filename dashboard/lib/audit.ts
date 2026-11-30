// Lightweight audit log for API access.
// In production ship to a durable sink (KV list, Axiom, etc.).

export type AuditEvent = {
  ts: number;
  action: string;
  keyHash?: string;
  ipHash?: string;
  status: number;
  detail?: string;
};

const g = globalThis as unknown as { __nvm_audit?: AuditEvent[] };
if (!g.__nvm_audit) g.__nvm_audit = [];

export function audit(ev: Omit<AuditEvent, "ts">) {
  g.__nvm_audit!.push({ ...ev, ts: Date.now() });
  if (g.__nvm_audit!.length > 500) {
    g.__nvm_audit!.splice(0, g.__nvm_audit!.length - 500);
  }
  // Also emit to server log for Vercel
  console.log(
    JSON.stringify({ type: "nvm_audit", ...ev, ts: Date.now() })
  );
}

export function recentAudit(limit = 50): AuditEvent[] {
  return (g.__nvm_audit || []).slice(-limit).reverse();
}
