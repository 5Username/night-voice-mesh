package dtn

import (
	"testing"
	"time"
)

func TestEnqueueDequeue(t *testing.T) {
	q := NewQueue(4)
	p1 := &EventPacket{PacketID: 1, NodeID: "n1", Class: "GunshotLike", Confidence: 0.9}
	p2 := &EventPacket{PacketID: 2, NodeID: "n2", Class: "Vehicle", Confidence: 0.8}
	if !q.Enqueue(p1) || !q.Enqueue(p2) {
		t.Fatal("enqueue failed")
	}
	if q.Enqueue(p1) {
		t.Fatal("duplicate should be rejected")
	}
	if q.Len() != 2 {
		t.Fatalf("len=%d", q.Len())
	}
}

func TestScorePreference(t *testing.T) {
	q := NewQueue(8)
	low := &EventPacket{PacketID: 10, Confidence: 0.5, HopCount: 3, TTL: 1}
	high := &EventPacket{PacketID: 11, Confidence: 0.95, HopCount: 0, TTL: 5}
	q.Enqueue(low)
	q.Enqueue(high)
	got := q.Dequeue()
	if got.PacketID != 11 {
		t.Fatalf("expected higher-score packet first, got %d", got.PacketID)
	}
}

func TestCustodyAck(t *testing.T) {
	q := NewQueue(4)
	q.MarkPending(42)
	q.Ack(42)
	// no panic / correct internal state is enough for scaffold
}

func TestForgetOld(t *testing.T) {
	q := NewQueue(8)
	q.Enqueue(&EventPacket{PacketID: 99})
	q.ForgetOld(0)
	if !q.Enqueue(&EventPacket{PacketID: 99}) {
		t.Fatal("should allow re-enqueue after forget")
	}
}

func TestSimulation(t *testing.T) {
	q := NewQueue(16)
	pkt := &EventPacket{
		PacketID:   NewPacketID(),
		NodeID:     "sensor-01",
		Timestamp:  time.Now().Unix(),
		Class:      "GunshotLike",
		Confidence: 0.92,
		TTL:        3,
	}
	q.Enqueue(pkt)
	logic := &RelayLogic{Q: q, Self: "relay-A"}
	logic.ForwardPending()
}
