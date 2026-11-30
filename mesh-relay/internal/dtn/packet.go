package dtn

import (
	"time"
)

type EventPacket struct {
	PacketID       uint64
	NodeID         string
	Timestamp      int64
	Class          string
	Confidence     float32
	FeatureSummary []float32
	TTL            uint8
	HopCount       uint8
	Custody        bool
	Score          float32 // multi-hop preference score
}

func NewPacketID() uint64 {
	return uint64(time.Now().UnixNano())
}

// Basic multi-hop scoring: prefer higher confidence, lower hop count, remaining TTL.
func (p *EventPacket) ComputeScore() float32 {
	hopPenalty := float32(p.HopCount) * 0.08
	ttlBonus := float32(p.TTL) * 0.05
	score := p.Confidence - hopPenalty + ttlBonus
	if score < 0 {
		score = 0
	}
	if score > 1 {
		score = 1
	}
	p.Score = score
	return score
}
