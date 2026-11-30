package main

import (
	"fmt"
	"log"
	"time"

	"github.com/5Username/night-voice-mesh/mesh-relay/internal/dtn"
)

// Simple DTN simulation: three logical nodes, store-and-forward of metadata.
func main() {
	log.Println("Night-Voice Mesh DTN simulation (metadata only)")

	q1 := dtn.NewQueue(32)
	q2 := dtn.NewQueue(32)

	// Sensor emits high-confidence event
	pkt := &dtn.EventPacket{
		PacketID:   dtn.NewPacketID(),
		NodeID:     "village-node-07",
		Timestamp:  time.Now().Unix(),
		Class:      "GunshotLike",
		Confidence: 0.91,
		TTL:        4,
		Custody:    true,
	}

	fmt.Printf("Sensor emits packet %d (%s)\n", pkt.PacketID, pkt.Class)
	q1.Enqueue(pkt)

	// Relay 1 takes custody
	if p := q1.Dequeue(); p != nil {
		fmt.Printf("Relay-1 accepted custody of %d\n", p.PacketID)
		q2.Enqueue(p)
	}

	// Relay 2 delivers toward gateway
	if p := q2.Dequeue(); p != nil {
		fmt.Printf("Relay-2 forwarding %d to gateway (confidence=%.2f)\n", p.PacketID, p.Confidence)
	}

	fmt.Println("Simulation complete — no audio was ever involved.")
}
