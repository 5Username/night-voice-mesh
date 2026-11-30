# Security & Privacy Review — Cycle 7

## Controls added this cycle
- Next.js middleware login gate for dashboard UI (`DASHBOARD_PASSWORD`)
- Sliding-window duty-cycle guard structure in firmware (limits intentionally left as placeholders to be filled from real regulations / measurements)
- Rate limit and audit log moved to Vercel KV when configured
- End-to-end test plan published

## Standing controls
- No raw audio path; API rejects audio-like fields
- Timing-safe API key auth, fail-closed
- Night-mode sampling gate
- Non-semantic features only
- Open design

## Open recommendations
1. Replace structural duty-cycle numbers with jurisdiction-specific measured limits before any radio transmission in the field.
2. Add CSRF protection / same-site hardening review for the cookie session.
3. External privacy review before pilot deployments.
4. Physical security policy for nodes.
