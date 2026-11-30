import { NextRequest, NextResponse } from "next/server";

export async function POST(req: NextRequest) {
  const body = await req.json().catch(() => null);
  const expected = process.env.DASHBOARD_PASSWORD;

  if (!expected) {
    // No password configured — treat as open (dev)
    const res = NextResponse.json({ ok: true });
    res.cookies.set("nvm_session", "open", { httpOnly: true, path: "/", sameSite: "lax" });
    return res;
  }

  if (!body || body.password !== expected) {
    return NextResponse.json({ error: "unauthorized" }, { status: 401 });
  }

  const res = NextResponse.json({ ok: true });
  res.cookies.set("nvm_session", expected, {
    httpOnly: true,
    path: "/",
    sameSite: "lax",
    secure: process.env.NODE_ENV === "production",
    maxAge: 60 * 60 * 12, // 12 h
  });
  return res;
}
