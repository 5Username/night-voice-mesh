import { NextRequest, NextResponse } from "next/server";
import { verifyApiKey, extractBearer, hashIp } from "../../../lib/auth";
import { insertEvent, listEvents, EventRecord } from "../../../lib/store";
import { checkRateLimit } from "../../../lib/rateLimit";
import { audit } from "../../../lib/audit";

const MAX_BODY_BYTES = 8_192;

export async function POST(req: NextRequest) {
  const key = extractBearer(req);
  const ipHash = hashIp(req.headers.get("x-forwarded-for") || null);
  const rlKey = key ? `k:${key.slice(0, 8)}` : `ip:${ipHash || "unknown"}`;

  const rl = await checkRateLimit(rlKey);
  if (!rl.ok) {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 429, detail: "rate_limited" });
    return NextResponse.json({ error: "rate limited" }, { status: 429 });
  }

  if (!verifyApiKey(key)) {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 401, detail: "unauthorized" });
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const cl = req.headers.get("content-length");
  if (cl && Number(cl) > MAX_BODY_BYTES) {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 413, detail: "body_too_large" });
    return NextResponse.json({ error: "payload too large" }, { status: 413 });
  }

  const body = await req.json().catch(() => null);
  if (!body || typeof body !== "object") {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 400, detail: "invalid_json" });
    return NextResponse.json({ error: "invalid payload" }, { status: 400 });
  }

  if (!body.node_id || !body.class || typeof body.confidence !== "number") {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 400, detail: "missing_fields" });
    return NextResponse.json({ error: "missing required metadata fields" }, { status: 400 });
  }

  if (body.audio || body.pcm || body.waveform || body.samples || body.spectrogram) {
    await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 400, detail: "audio_rejected" });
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
    source_ip_hash: ipHash,
    lat: typeof body.lat === "number" ? body.lat : undefined,
    lon: typeof body.lon === "number" ? body.lon : undefined,
  };

  await insertEvent(rec);
  await audit({ action: "POST /api/events", keyHash: key?.slice(0, 6), ipHash, status: 200, detail: rec.class });
  return NextResponse.json({ ok: true, id: rec.id });
}

export async function GET(req: NextRequest) {
  const key = extractBearer(req);
  const ipHash = hashIp(req.headers.get("x-forwarded-for") || null);
  const rlKey = key ? `k:${key.slice(0, 8)}` : `ip:${ipHash || "unknown"}`;

  const rl = await checkRateLimit(rlKey);
  if (!rl.ok) {
    await audit({ action: "GET /api/events", keyHash: key?.slice(0, 6), ipHash, status: 429 });
    return NextResponse.json({ error: "rate limited" }, { status: 429 });
  }

  if (!verifyApiKey(key)) {
    await audit({ action: "GET /api/events", keyHash: key?.slice(0, 6), ipHash, status: 401 });
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const limit = Math.min(Number(req.nextUrl.searchParams.get("limit")) || 50, 200);
  const events = await listEvents(limit);
  await audit({ action: "GET /api/events", keyHash: key?.slice(0, 6), ipHash, status: 200, detail: `n=${events.length}` });
  return NextResponse.json({ events });
}
