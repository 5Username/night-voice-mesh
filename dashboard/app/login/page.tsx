"use client";

import { useState } from "react";
import { useRouter, useSearchParams } from "next/navigation";

export default function LoginPage() {
  const [pw, setPw] = useState("");
  const [err, setErr] = useState("");
  const router = useRouter();
  const search = useSearchParams();
  const from = search.get("from") || "/";

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    setErr("");
    const res = await fetch("/api/login", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ password: pw }),
    });
    if (res.ok) {
      router.push(from);
      router.refresh();
    } else {
      setErr("Invalid password");
    }
  }

  return (
    <main style={{ maxWidth: 360, margin: "4rem auto", fontFamily: "system-ui" }}>
      <h1>Night-Voice Mesh</h1>
      <p style={{ color: "#555" }}>Operator login</p>
      <form onSubmit={onSubmit} style={{ display: "flex", flexDirection: "column", gap: 12 }}>
        <input
          type="password"
          value={pw}
          onChange={(e) => setPw(e.target.value)}
          placeholder="Dashboard password"
          style={{ padding: 10, fontSize: 16 }}
          autoFocus
        />
        <button type="submit" style={{ padding: 10, fontSize: 16 }}>
          Sign in
        </button>
        {err && <p style={{ color: "#c0392b" }}>{err}</p>}
      </form>
    </main>
  );
}
