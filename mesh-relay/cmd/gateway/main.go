package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"log"
	"net/http"
	"os"
	"time"

	"github.com/5Username/night-voice-mesh/mesh-relay/internal/dtn"
)

// Simple gateway that takes DTN metadata packets and POSTs them to the operator API.
// This closes the software loop: mesh simulation → HTTP → dashboard.

func main() {
	api := env("NVM_API", "http://localhost:3000/api/events")
	key := env("NVM_API_KEY", "devkey")

	log.Println("Night-Voice Mesh gateway starting")
	log.Println("Target API:", api)

	q := dtn.NewQueue(64)

	// Simulate a few high-confidence events arriving via the mesh
	events := []*dtn.EventPacket{
		{
			PacketID:   dtn.NewPacketID(),
			NodeID:     "node-02",
			Timestamp:  time.Now().Unix(),
			Class:      "GunshotLike",
			Confidence: 0.94,
			TTL:        4,
		},
		{
			PacketID:   dtn.NewPacketID(),
			NodeID:     "node-05",
			Timestamp:  time.Now().Unix(),
			Class:      "Vehicle",
			Confidence: 0.81,
			TTL:        3,
		},
	}

	for _, p := range events {
		p.ComputeScore()
		q.Enqueue(p)
	}

	for {
		p := q.Dequeue()
		if p == nil {
			break
		}
		if err := postMetadata(api, key, p); err != nil {
			log.Printf("post failed for %d: %v", p.PacketID, err)
		} else {
			log.Printf("forwarded %s from %s (conf=%.2f)", p.Class, p.NodeID, p.Confidence)
		}
	}

	log.Println("Gateway finished draining queue")
}

func postMetadata(api, key string, p *dtn.EventPacket) error {
	body := map[string]interface{}{
		"node_id":    p.NodeID,
		"class":      p.Class,
		"confidence": p.Confidence,
		"timestamp":  p.Timestamp,
		// Demo coordinates — real nodes would supply their own if available
		"lat": 0.50 + float64(p.PacketID%100)/10000,
		"lon": 35.25 + float64(p.PacketID%100)/10000,
	}
	b, _ := json.Marshal(body)
	req, err := http.NewRequest(http.MethodPost, api, bytes.NewReader(b))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", "Bearer "+key)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode >= 300 {
		return fmt.Errorf("status %d", resp.StatusCode)
	}
	return nil
}

func env(k, def string) string {
	if v := os.Getenv(k); v != "" {
		return v
	}
	return def
}
