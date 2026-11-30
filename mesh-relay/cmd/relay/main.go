package main

import (
	"log"
	"time"

	"github.com/5Username/night-voice-mesh/mesh-relay/internal/dtn"
)

func main() {
	log.Println("night-voice-mesh DTN relay starting (metadata only)")

	q := dtn.NewQueue(256)
	logic := &dtn.RelayLogic{
		Q:    q,
		Self: "relay-001",
	}

	// Background cleanup of seen-packet map
	go func() {
		for {
			time.Sleep(5 * time.Minute)
			q.ForgetOld(24 * time.Hour)
		}
	}()

	// Main loop would block on radio RX and periodically call ForwardPending.
	// For scaffold we just keep the process alive.
	select {}
}
