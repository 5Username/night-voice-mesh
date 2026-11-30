import { NextRequest, NextResponse } from "next/server";
import { verifyApiKey, extractBearer, hashIp } from "../../../lib/auth";
import { insertEvent, listEvents, EventRecord } from "../../../lib/store";

export async function POST(req: NextRequest) {
  const key = extractBearer(req);
  if (!verifyApiKey(key)) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const body = await req.json().catch(() => null);
  if (!body || typeof body !== "object") {
    return NextResponse.json({ error: "invalid payload" }, { status: 400 });
  }

  if (!body.node_id || !body.class || typeof body.confidence !== "number") {
    return NextResponse.json({ error: "missing required metadata fields" }, { status: 400 });
  }

  if (body.audio || body.pcm || body.waveform || body.samples || body.spectrogram) {
    return NextResponse.json({ error: "audio payloads are not accepted by design" }, { status: 400 });
  }

  const conf = Number(body.confidence);
  if (conf < 0 || conf > 1) {
    return NextResponse.json({ error: "confidence must be 0..1" }, { status: 400 });
  }

  const rec: EventRecord = {
    id: `${body.node_id}-${body.timestamp || Date.now()}-${Math.random().toString(36).slice(2, 9)}`,
    node_id: String(body.node_id).slice(0, 64),
    class: String(body.class).slice(0, 32),
    confidence: conf,
    timestamp: Number(body.timestamp) || Math.floor(Date.now() / 1000),
    feature_summary: Array.isArray(body.feature_summary)
      ? body.feature_summary.slice(0, 8).map(Number)
      : undefined,
    received_at: Date.now(),
    source_ip_hash: hashIp(req.headers.get("x-forwarded-for") || null),
    lat: typeof body.lat === "number" ? body.lat : undefined,
    lon: typeof body.lon === "number" ? body.lon : undefined,
  };

  await insertEvent(rec);
  return NextResponse.json({ ok: true, id: rec.id });
}

export async function GET(req: NextRequest) {
  const key = extractBearer(req);
  if (!verifyApiKey(key)) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }
  const limit = Math.min(Number(req.nextUrl.searchParams.get("limit")) || 50, 200);
  const events = await listEvents(limit);
  return NextResponse.json({ events });
}
