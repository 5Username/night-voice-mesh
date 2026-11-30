package main

import (
	"log"
)

// Night-Voice Mesh — Go DTN / mesh relay
// Accepts metadata packets only. No audio payloads are ever handled.

func main() {
	log.Println("night-voice-mesh relay scaffold starting")
	// TODO: radio interface, store-and-forward queue, duplicate suppression,
	// opportunistic uplink when a gateway is reachable.
}
