import { listEvents } from "../lib/store";
import EventMap from "./components/EventMap";

export default async function Home() {
  // NOTE: For any non-dev deployment this page must be protected
  // (middleware, server-side session, or require API key via a login gate).
  const events = await listEvents(50).catch(() => []);

  const mapEvents = events.map((e) => ({
    id: e.id,
    node_id: e.node_id,
    class: e.class,
    confidence: e.confidence,
    timestamp: e.timestamp,
    lat: e.lat,
    lon: e.lon,
  }));

  return (
    <main style={{ padding: "1.5rem", fontFamily: "system-ui", maxWidth: 1100, margin: "0 auto" }}>
      <h1>Night-Voice Mesh — Operator Dashboard</h1>
      <p style={{ color: "#444" }}>
        Metadata-only. No audio. Auth required on API. Protect this page in production.
      </p>

      <section style={{ marginTop: "1.25rem" }}>
        <h2>Event Map</h2>
        <EventMap events={mapEvents} />
      </section>

      <section style={{ marginTop: "1.5rem" }}>
        <h2>Recent Events</h2>
        {events.length === 0 ? (
          <p style={{ color: "#888" }}>No events yet.</p>
        ) : (
          <table style={{ width: "100%", borderCollapse: "collapse", fontSize: 14 }}>
            <thead>
              <tr style={{ textAlign: "left", borderBottom: "2px solid #ddd" }}>
                <th style={{ padding: 6 }}>Time (UTC)</th>
                <th style={{ padding: 6 }}>Node</th>
                <th style={{ padding: 6 }}>Class</th>
                <th style={{ padding: 6 }}>Conf</th>
                <th style={{ padding: 6 }}>Location</th>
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
                      ? `${e.lat.toFixed(4)}, ${e.lon.toFixed(4)}`
                      : "—"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </main>
  );
}
