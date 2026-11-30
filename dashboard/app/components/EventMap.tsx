"use client";

import { useEffect, useRef } from "react";

export type MapEvent = {
  id: string;
  node_id: string;
  class: string;
  confidence: number;
  timestamp: number;
  lat?: number;
  lon?: number;
};

export default function EventMap({ events }: { events: MapEvent[] }) {
  const mapRef = useRef<HTMLDivElement>(null);
  const mapInstance = useRef<any>(null);

  useEffect(() => {
    if (typeof window === "undefined" || !mapRef.current) return;

    let cancelled = false;

    (async () => {
      const L = await import("leaflet");
      if (cancelled || !mapRef.current) return;

      if (mapInstance.current) {
        mapInstance.current.remove();
      }

      const map = L.map(mapRef.current).setView([0.52, 35.27], 7); // approximate western Kenya default
      L.tileLayer("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png", {
        attribution: "&copy; OpenStreetMap",
        maxZoom: 18,
      }).addTo(map);

      const located = events.filter((e) => e.lat != null && e.lon != null);
      located.forEach((e) => {
        const color =
          e.class === "GunshotLike"
            ? "#c0392b"
            : e.class === "Vehicle"
            ? "#2980b9"
            : "#27ae60";
        const marker = L.circleMarker([e.lat!, e.lon!], {
          radius: 7,
          color,
          fillColor: color,
          fillOpacity: 0.75,
        }).addTo(map);
        marker.bindPopup(
          `<strong>${e.class}</strong><br/>Node: ${e.node_id}<br/>Conf: ${
            (e.confidence * 100).toFixed(0)
          }%<br/>${new Date(e.timestamp * 1000).toISOString()}`
        );
      });

      if (located.length > 0) {
        const bounds = L.latLngBounds(located.map((e) => [e.lat!, e.lon!] as [number, number]));
        map.fitBounds(bounds.pad(0.2));
      }

      mapInstance.current = map;
    })();

    return () => {
      cancelled = true;
      if (mapInstance.current) {
        mapInstance.current.remove();
        mapInstance.current = null;
      }
    };
  }, [events]);

  return (
    <div
      ref={mapRef}
      style={{ height: 400, width: "100%", borderRadius: 8, border: "1px solid #ccc" }}
    />
  );
}
