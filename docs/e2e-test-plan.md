# End-to-End Test Plan
Synthetic metadata → API → Map

## Goal
Verify that a high-confidence metadata event can travel from a synthetic producer into the operator dashboard map without any audio path.

## Prerequisites
- Dashboard running (`npm run dev`)
- `NVM_API_KEY` set
- Optional: `DASHBOARD_PASSWORD` set (then login works)
- Optional: Vercel KV env vars for durable store

## Steps

1. **Health / auth**
   ```bash
   curl -s -o /dev/null -w "%{http_code}" \
     -H "Authorization: Bearer $NVM_API_KEY" \
     http://localhost:3000/api/events
   ```
   Expect 200.

2. **Reject audio**
   ```bash
   curl -s -X POST http://localhost:3000/api/events \
     -H "Authorization: Bearer $NVM_API_KEY" \
     -H "Content-Type: application/json" \
     -d '{"node_id":"t1","class":"GunshotLike","confidence":0.9,"audio":"deadbeef"}'
   ```
   Expect 400 and "audio payloads are not accepted".

3. **Inject synthetic metadata**
   ```bash
   curl -s -X POST http://localhost:3000/api/events \
     -H "Authorization: Bearer $NVM_API_KEY" \
     -H "Content-Type: application/json" \
     -d '{
       "node_id": "village-07",
       "class": "GunshotLike",
       "confidence": 0.93,
       "timestamp": '$(date +%s)',
       "lat": 0.52,
       "lon": 35.27,
       "feature_summary": [0.81, 0.4, 1200, 0.2]
     }'
   ```
   Expect `{ "ok": true, "id": "..." }`.

4. **List events**
   ```bash
   curl -s -H "Authorization: Bearer $NVM_API_KEY" \
     http://localhost:3000/api/events | jq .
   ```
   Confirm the event appears.

5. **Map UI**
   - Open the dashboard (login if `DASHBOARD_PASSWORD` is set).
   - Confirm a marker appears near the injected coordinates.
   - Popup shows class, node, confidence, timestamp only.

6. **Rate limit (optional)**
   - Rapidly send >60 requests in one minute with the same key.
   - Expect HTTP 429.

7. **Audit**
   - Check server logs for `nvm_audit` JSON lines corresponding to the above actions.

## Success criteria
- Only metadata is accepted and displayed.
- Audio fields are rejected.
- Map shows the synthetic event.
- Auth and rate limits behave as designed.
- No raw audio is ever stored or rendered.
