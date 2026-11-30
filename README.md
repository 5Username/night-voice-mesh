# Night-Voice Mesh

Privacy-preserving solar-powered acoustic event mesh for authorized community security and research.

**No continuous audio. Metadata only. Open by design.**

## Cycle 7 status
- Dashboard login gate (middleware + `/login`)
- Sliding-window duty-cycle accounting in firmware (structural)
- Five KiCad schematic sheet notes (MCU, Audio, Radio, Power, Sensors)
- Rate limit + audit log prefer Vercel KV
- End-to-end test plan: synthetic metadata → API → map

## Quick start
```bash
cd dashboard
npm install
NVM_API_KEY=devkey DASHBOARD_PASSWORD=devpass npm run dev
```

See [docs/e2e-test-plan.md](docs/e2e-test-plan.md) for verification steps.

## Docs
- [Architecture](docs/architecture.md)
- [Privacy & Dual-Use](docs/privacy-and-dual-use.md)
- [Security & Privacy Review](docs/security-privacy-review.md)
- [E2E Test Plan](docs/e2e-test-plan.md)
