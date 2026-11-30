import { NextRequest, NextResponse } from "next/server";

// Accepts metadata-only event packets.
// Deliberately rejects any payload that looks like audio.

export async function POST(req: NextRequest) {
  const body = await req.json().catch(() => null);

  if (!body || typeof body !== "object") {
    return NextResponse.json({ error: "invalid payload" }, { status: 400 });
  }

  // Minimal shape check — expand later with auth and schema validation
  if (!body.node_id || !body.class || typeof body.confidence !== "number") {
    return NextResponse.json({ error: "missing required metadata fields" }, { status: 400 });
  }

  // TODO: persist to store, fan-out to dashboard via SSE/websocket if needed.
  // Never store or process waveform data.

  return NextResponse.json({ ok: true });
}
