async function getEvents() {
  // In real deploy this would call the same-origin API with auth.
  // Scaffold shows static structure.
  return [] as Array<{
    id: string;
    node_id: string;
    class: string;
    confidence: number;
    timestamp: number;
  }>;
}

export default async function Home() {
  const events = await getEvents();

  return (
    <main style={{ padding: "2rem", fontFamily: "system-ui", maxWidth: 900 }}>
      <h1>Night-Voice Mesh — Operator Dashboard</h1>
      <p style={{ color: "#444" }}>
        Metadata-only view. No audio endpoints exist by design. High-confidence
        events only.
      </p>

      <section style={{ marginTop: "2rem" }}>
        <h2>Recent Events</h2>
        {events.length === 0 ? (
          <p style={{ color: "#888" }}>No events yet (scaffold).</p>
        ) : (
          <ul>
            {events.map((e) => (
              <li key={e.id}>
                {new Date(e.timestamp * 1000).toISOString()} — {e.node_id} —{" "}
                {e.class} ({(e.confidence * 100).toFixed(0)}%)
              </li>
            ))}
          </ul>
        )}
      </section>

      <section style={{ marginTop: "2rem" }}>
        <h2>System Notes</h2>
        <ul>
          <li>API-key authentication via Authorization header or Bearer token</li>
          <li>In-memory persistence (replace with durable store for production)</li>
          <li>Audio / PCM / waveform fields are rejected at the API</li>
        </ul>
      </section>
    </main>
  );
}
