import { NextRequest, NextResponse } from "next/server";

// Simple login gate for the dashboard UI.
// Set DASHBOARD_PASSWORD in the environment.
// API routes (/api/*) continue to use NVM_API_KEY and are not blocked here.

const PUBLIC = ["/login", "/api"];

export function middleware(req: NextRequest) {
  const { pathname } = req.nextUrl;

  // Allow API and login page through
  if (PUBLIC.some((p) => pathname.startsWith(p))) {
    return NextResponse.next();
  }

  const password = process.env.DASHBOARD_PASSWORD;
  if (!password) {
    // No password configured → allow (dev convenience). Set the env var in production.
    return NextResponse.next();
  }

  const session = req.cookies.get("nvm_session")?.value;
  if (session === password) {
    return NextResponse.next();
  }

  const loginUrl = req.nextUrl.clone();
  loginUrl.pathname = "/login";
  loginUrl.searchParams.set("from", pathname);
  return NextResponse.redirect(loginUrl);
}

export const config = {
  matcher: ["/((?!_next/static|_next/image|favicon.ico).*)"],
};
