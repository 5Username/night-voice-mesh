import { listEvents } from "../lib/store";

export default async function Home() {
  // In production the page should also be behind auth or use a server action with key.
  // For scaffold we show structure; real deployments must protect this route.
  const events = await listEvents(30).catch(() => []);

  return (
    <main style={{ padding: "1.5rem", fontFamily: "system-ui", maxWidth: 1100, margin: "0 auto" }}>
      <h1>Night-Voice Mesh — Operator Dashboard</h1>
      <p style={{ color: "#444" }}>
        Metadata-only. No audio endpoints. High-confidence events only.
      </p>

      <section style={{ marginTop: "1.5rem" }}>
        <h2>Map (simple)</h2>
        <div
          id="map"
          style={{
            height: 360,
            background: "#e8f0e8",
            border: "1px solid #ccc",
            borderRadius: 8,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            color: "#555",
            position: "relative",
          }}
        >
          {/* Placeholder map surface. Replace with Leaflet / MapLibre when ready. */}
          <div style={{ textAlign: "center" }}>
            <div>Event map surface</div>
            <div style={{ fontSize: 14, marginTop: 8 }}>
              {events.filter((e) => e.lat != null && e.lon != null).length} located events
            </div>
            <div style={{ fontSize: 12, marginTop: 4, color: "#777" }}>
              Integrate Leaflet or MapLibre + OpenStreetMap tiles in next iteration
            </div>
          </div>
        </div>
      </section>

      <section style={{ marginTop: "1.5rem" }}>
        <h2>Recent Events</h2>
        {events.length === 0 ? (
          <p style={{ color: "#888" }}>No events yet.</p>
        ) : (
          <table style={{ width: "100%", borderCollapse: "collapse", fontSize: 14 }}>
            <thead>
              <tr style={{ textAlign: "left", borderBottom: "2px solid #ddd" }}>
                <th style={{ padding: 6 }}>Time</th>
                <th style={{ padding: 6 }}>Node</th>
                <th style={{ padding: 6 }}>Class</th>
                <th style={{ padding: 6 }}>Conf</th>
                <th style={{ padding: 6 }}>Loc</th>
              </tr>
            </thead>
            <tbody>
              {events.map((e) => (
                <tr key={e.id} style={{ borderBottom: "1px solid #eee" }}>
                  <td style={{ padding: 6 }}>
                    {new Date(e.timestamp * 1000).toISOString().replace("T", " ").slice(0, 19)}
                  </td>
                  <td style={{ padding: 6 }}>{e.node_id}</td>
                  <td style={{ padding: 6 }}>{e.class}</td>
                  <td style={{ padding: 6 }}>{(e.confidence * 100).toFixed(0)}%</td>
                  <td style={{ padding: 6 }}>
                    {e.lat != null && e.lon != null
                      ? `${e.lat.toFixed(3)}, ${e.lon.toFixed(3)}`
                      : "—"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section style={{ marginTop: "2rem", fontSize: 13, color: "#666" }}>
        <strong>Security notes</strong>
        <ul>
          <li>API requires NVM_API_KEY (timing-safe)</li>
          <li>Audio / PCM / waveform fields are rejected</li>
          <li>Store prefers Vercel KV when KV_REST_API_* env vars are set</li>
        </ul>
      </section>
    </main>
  );
}
