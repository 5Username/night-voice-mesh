import { NextRequest, NextResponse } from "next/server";
import { verifyApiKey, extractBearer } from "../../../../lib/auth";
import { insertEvent, EventRecord } from "../../../../lib/store";

/**
 * Demo-only endpoint to seed a few synthetic metadata events.
 * Disabled unless NVM_ALLOW_DEMO_SEED=1.
 * Never accepts or stores audio.
 */
export async function POST(req: NextRequest) {
  if (process.env.NVM_ALLOW_DEMO_SEED !== "1") {
    return NextResponse.json({ error: "demo seed disabled" }, { status: 403 });
  }

  const key = extractBearer(req);
  if (!verifyApiKey(key)) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const seeds: Omit<EventRecord, "id" | "received_at">[] = [
    {
      node_id: "node-01",
      class: "GunshotLike",
      confidence: 0.91,
      timestamp: Math.floor(Date.now() / 1000) - 600,
      lat: 0.52,
      lon: 35.27,
      feature_summary: [0.82, 0.35, 1400, 0.15],
    },
    {
      node_id: "node-03",
      class: "Vehicle",
      confidence: 0.78,
      timestamp: Math.floor(Date.now() / 1000) - 300,
      lat: 0.48,
      lon: 35.22,
      feature_summary: [0.25, 0.55, 900, 0.42],
    },
    {
      node_id: "node-07",
      class: "UnusualVoiceActivity",
      confidence: 0.86,
      timestamp: Math.floor(Date.now() / 1000) - 120,
      lat: 0.55,
      lon: 35.31,
      feature_summary: [0.40, 0.48, 1800, 0.28],
    },
  ];

  const ids: string[] = [];
  for (const s of seeds) {
    const rec: EventRecord = {
      ...s,
      id: `${s.node_id}-${s.timestamp}-seed`,
      received_at: Date.now(),
    };
    await insertEvent(rec);
    ids.push(rec.id);
  }

  return NextResponse.json({ ok: true, seeded: ids.length, ids });
}
