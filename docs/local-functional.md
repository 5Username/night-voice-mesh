# Local Functional System

This document describes how to run the **software** side of Night-Voice Mesh end-to-end on a development machine. Hardware (ESP32-C3 + INMP441 + SX1262) still requires physical bring-up.

## What works locally

| Layer              | Status                                      |
|--------------------|---------------------------------------------|
| Operator dashboard | Functional (Next.js + Leaflet map)          |
| API + auth         | Functional (API key + optional UI password) |
| Rate limit / audit | Functional (memory or Vercel KV)            |
| Event store        | Functional (memory or Vercel KV)            |
| Go DTN core        | Unit-tested + simulation binary             |
| Go gateway         | Posts mesh metadata into the API            |
| Python injector    | Posts synthetic metadata events             |
| Firmware           | Embassy skeleton — needs real board         |
| KiCad / PCB        | Notes + netlist — needs drawing & fabrication |

## Quick start (full local loop)

```bash
# Terminal 1 — dashboard
cd dashboard
npm install
NVM_API_KEY=devkey NVM_ALLOW_DEMO_SEED=1 npm run dev

# Terminal 2 — inject demo events
python3 scripts/e2e_inject.py -n 6

# Or use the Go gateway simulation
cd mesh-relay
go run ./cmd/gateway

# Optional: seed via API
curl -X POST http://localhost:3000/api/demo/seed \
  -H "Authorization: Bearer devkey"
```

Open http://localhost:3000 — you should see markers on the map and rows in the table.

## Privacy reminder

- Only metadata (class, confidence, optional coarse location, short feature summary) is ever sent or stored.
- The API rejects any payload containing audio / pcm / waveform / samples fields.
- No continuous streaming exists in any component.

## Next hardware steps

1. Flash the embassy blink + analysis skeleton to an ESP32-C3 board.
2. Wire INMP441 (I2S) and confirm short-window sampling.
3. Attach SX1262 and implement the real SPI TX path behind the duty-cycle guard.
4. Draw the five KiCad sheets and produce a first PCB.
