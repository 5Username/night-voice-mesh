// Auth hardening for the operator API.
// Primary: static API key via env.
// Additional: simple constant-time compare, optional IP allow-list scaffold.

import { createHash, timingSafeEqual } from "crypto";

export function verifyApiKey(provided: string | null | undefined): boolean {
  const expected = process.env.NVM_API_KEY;
  if (!expected) {
    // Fail closed in production-like settings; allow only if explicitly opened
    if (process.env.NVM_ALLOW_INSECURE === "1") return true;
    return false;
  }
  if (!provided) return false;

  const a = Buffer.from(provided);
  const b = Buffer.from(expected);
  if (a.length !== b.length) return false;
  try {
    return timingSafeEqual(a, b);
  } catch {
    return false;
  }
}

export function extractBearer(req: Request): string | null {
  const h = req.headers.get("authorization") || "";
  if (h.startsWith("Bearer ")) return h.slice(7).trim();
  // Also accept raw key in X-Api-Key
  const x = req.headers.get("x-api-key");
  if (x) return x.trim();
  return null;
}

export function hashIp(ip: string | null): string | undefined {
  if (!ip) return undefined;
  return createHash("sha256").update(ip + (process.env.NVM_IP_SALT || "nvm")).digest("hex").slice(0, 16);
}
