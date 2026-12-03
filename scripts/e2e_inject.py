#!/usr/bin/env python3
"""
Night-Voice Mesh — End-to-end synthetic event injector
Posts metadata-only events to the local dashboard API so the map and table update.
No audio is ever generated or sent.
"""

import argparse
import json
import os
import random
import time
import urllib.request

API = os.environ.get("NVM_API", "http://localhost:3000/api/events")
KEY = os.environ.get("NVM_API_KEY", "devkey")

# Approximate locations around western / Rift Valley Kenya for demo markers
LOCATIONS = [
    (0.52, 35.27),   # near Eldoret / Uasin Gishu
    (0.30, 35.60),
    (-0.10, 36.00),
    (0.05, 34.80),
    (0.45, 35.10),
]

CLASSES = ["GunshotLike", "Vehicle", "UnusualVoiceActivity"]

def post_event(node_id: str, cls: str, conf: float, lat: float, lon: float):
    payload = {
        "node_id": node_id,
        "class": cls,
        "confidence": round(conf, 3),
        "timestamp": int(time.time()),
        "lat": lat,
        "lon": lon,
        "feature_summary": [
            round(random.uniform(0.3, 0.95), 3),
            round(random.uniform(0.1, 0.7), 3),
            round(random.uniform(800, 2500), 1),
            round(random.uniform(0.05, 0.5), 3),
        ],
    }
    data = json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(
        API,
        data=data,
        headers={
            "Content-Type": "application/json",
            "Authorization": f"Bearer {KEY}",
        },
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=10) as resp:
        body = resp.read().decode()
        print(f"OK {cls:22s} node={node_id} conf={conf:.2f} -> {body}")

def main():
    parser = argparse.ArgumentParser(description="Inject synthetic metadata events")
    parser.add_argument("-n", "--count", type=int, default=5, help="Number of events")
    parser.add_argument("--delay", type=float, default=0.5, help="Delay between posts")
    args = parser.parse_args()

    print(f"Posting {args.count} synthetic metadata events to {API}")
    print("No audio is generated or transmitted.\n")

    for i in range(args.count):
        lat, lon = random.choice(LOCATIONS)
        # small jitter
        lat += random.uniform(-0.02, 0.02)
        lon += random.uniform(-0.02, 0.02)
        cls = random.choice(CLASSES)
        conf = random.uniform(0.72, 0.97)
        node = f"node-{random.randint(1, 12):02d}"
        try:
            post_event(node, cls, conf, lat, lon)
        except Exception as e:
            print(f"FAIL: {e}")
        time.sleep(args.delay)

    print("\nDone. Refresh the dashboard map.")

if __name__ == "__main__":
    main()
