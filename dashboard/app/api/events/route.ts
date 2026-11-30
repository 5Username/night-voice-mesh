import { NextRequest, NextResponse } from "next/server";

// In-memory store for scaffold. Replace with Vercel KV / Postgres / Turso later.
// Metadata only — never audio.

type EventRecord = {
  id: string;
  node_id: string;
  class: string;
  confidence: number;
  timestamp: number;
  feature_summary?: number[];
  received_at: number;
};

const globalStore = globalThis as unknown as { __nvm_events?: EventRecord[] };
if (!globalStore.__nvm_events) {
  globalStore.__nvm_events = [];
}
const events = globalStore.__nvm_events;

function checkAuth(req: NextRequest): boolean {
  const key = process.env.NVM_API_KEY;
  if (!key) {
    // Dev mode: allow if no key configured (document this risk)
    return true;
  }
  const header = req.headers.get("authorization") || "";
  const token = header.startsWith("Bearer ") ? header.slice(7) : header;
  return token === key;
}

export async function POST(req: NextRequest) {
  if (!checkAuth(req)) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const body = await req.json().catch(() => null);
  if (!body || typeof body !== "object") {
    return NextResponse.json({ error: "invalid payload" }, { status: 400 });
  }

  if (!body.node_id || !body.class || typeof body.confidence !== "number") {
    return NextResponse.json(
      { error: "missing required metadata fields" },
      { status: 400 }
    );
  }

  // Explicit rejection of anything that looks like audio
  if (body.audio || body.pcm || body.waveform || body.samples) {
    return NextResponse.json(
      { error: "audio payloads are not accepted" },
      { status: 400 }
    );
  }

  const record: EventRecord = {
    id: `${body.node_id}-${body.timestamp || Date.now()}-${Math.random()
      .toString(36)
      .slice(2, 8)}`,
    node_id: String(body.node_id),
    class: String(body.class),
    confidence: Number(body.confidence),
    timestamp: Number(body.timestamp) || Math.floor(Date.now() / 1000),
    feature_summary: Array.isArray(body.feature_summary)
      ? body.feature_summary.map(Number)
      : undefined,
    received_at: Date.now(),
  };

  events.push(record);
  // Keep only recent events in the scaffold store
  if (events.length > 500) {
    events.splice(0, events.length - 500);
  }

  return NextResponse.json({ ok: true, id: record.id });
}

export async function GET(req: NextRequest) {
  if (!checkAuth(req)) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  // Return newest first, limited
  const limit = Math.min(
    Number(req.nextUrl.searchParams.get("limit")) || 50,
    200
  );
  const sorted = [...events].sort((a, b) => b.received_at - a.received_at);
  return NextResponse.json({ events: sorted.slice(0, limit) });
}
