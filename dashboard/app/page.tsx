export default function Home() {
  return (
    <main style={{ padding: "2rem", fontFamily: "system-ui" }}>
      <h1>Night-Voice Mesh — Operator Dashboard</h1>
      <p>
        Metadata-only view. No audio endpoints exist by design.
      </p>
      <ul>
        <li>Event timeline (high-confidence only)</li>
        <li>Node health (solar / battery status when reported)</li>
        <li>Mesh topology snapshots</li>
      </ul>
      <p style={{ marginTop: "2rem", color: "#666" }}>
        Scaffold. Real map and API integration in Phase 5.
      </p>
    </main>
  );
}
