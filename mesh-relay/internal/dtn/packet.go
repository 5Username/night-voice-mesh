package dtn

import (
	"encoding/binary"
	"time"
)

// Metadata-only event packet. No audio fields by design.
type EventPacket struct {
	PacketID   uint64
	NodeID     string
	Timestamp  int64 // Unix seconds
	Class      string
	Confidence float32
	// Optional short non-invertible feature summary
	FeatureSummary []float32
	TTL            uint8  // hops or time-to-live
	Custody        bool   // simple custody-transfer flag
}

func (p *EventPacket) MarshalBinary() ([]byte, error) {
	// Compact binary form for LoRa / constrained links.
	// Implementation intentionally omits any waveform capability.
	buf := make([]byte, 0, 64)
	buf = binary.LittleEndian.AppendUint64(buf, p.PacketID)
	// NodeID, Class, etc. would be length-prefixed in a full codec.
	// Scaffold only.
	return buf, nil
}

func NewPacketID() uint64 {
	return uint64(time.Now().UnixNano())
}
