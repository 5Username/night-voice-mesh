// Durable-ish event store for the operator API.
// In production on Vercel prefer @vercel/kv, Postgres, or Turso.
// This module provides a clean interface so the backend can be swapped.

export type EventRecord = {
  id: string;
  node_id: string;
  class: string;
  confidence: number;
  timestamp: number;
  feature_summary?: number[];
  received_at: number;
  source_ip_hash?: string; // optional, privacy-preserving
};

// Simple global fallback for local / scaffold use.
const g = globalThis as unknown as { __nvm_events?: EventRecord[] };
if (!g.__nvm_events) g.__nvm_events = [];

export async function insertEvent(rec: EventRecord): Promise<void> {
  // TODO: replace body with KV / SQL insert
  g.__nvm_events!.push(rec);
  if (g.__nvm_events!.length > 1000) {
    g.__nvm_events!.splice(0, g.__nvm_events!.length - 1000);
  }
}

export async function listEvents(limit: number = 50): Promise<EventRecord[]> {
  const all = g.__nvm_events || [];
  return [...all].sort((a, b) => b.received_at - a.received_at).slice(0, limit);
}

export async function countEvents(): Promise<number> {
  return (g.__nvm_events || []).length;
}
