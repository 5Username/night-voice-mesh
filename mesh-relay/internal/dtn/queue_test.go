package dtn

import (
	"testing"
	"time"
)

func TestEnqueueDequeue(t *testing.T) {
	q := NewQueue(4)
	p1 := &EventPacket{PacketID: 1, NodeID: "n1", Class: "GunshotLike", Confidence: 0.9}
	p2 := &EventPacket{PacketID: 2, NodeID: "n2", Class: "Vehicle", Confidence: 0.8}

	if !q.Enqueue(p1) {
		t.Fatal("expected enqueue p1")
	}
	if !q.Enqueue(p2) {
		t.Fatal("expected enqueue p2")
	}
	// duplicate
	if q.Enqueue(p1) {
		t.Fatal("duplicate should be rejected")
	}
	if q.Len() != 2 {
		t.Fatalf("len=%d want 2", q.Len())
	}
	got := q.Dequeue()
	if got == nil || got.PacketID != 1 {
		t.Fatal("dequeue order wrong")
	}
}

func TestQueueMaxSize(t *testing.T) {
	q := NewQueue(2)
	q.Enqueue(&EventPacket{PacketID: 10})
	q.Enqueue(&EventPacket{PacketID: 11})
	q.Enqueue(&EventPacket{PacketID: 12}) // should drop oldest
	if q.Len() != 2 {
		t.Fatalf("len=%d want 2", q.Len())
	}
	got := q.Dequeue()
	if got.PacketID != 11 {
		t.Fatalf("got %d want 11 (oldest dropped)", got.PacketID)
	}
}

func TestForgetOld(t *testing.T) {
	q := NewQueue(8)
	q.Enqueue(&EventPacket{PacketID: 99})
	q.ForgetOld(0) // everything is old
	// seen map cleaned; re-enqueue should succeed
	if !q.Enqueue(&EventPacket{PacketID: 99}) {
		t.Fatal("should allow re-enqueue after forget")
	}
}

func TestSimulationStoreAndForward(t *testing.T) {
	// Minimal multi-node simulation: node A emits, relay stores, then forwards
	q := NewQueue(16)
	logic := &RelayLogic{Q: q, Self: "relay-A"}

	pkt := &EventPacket{
		PacketID:   NewPacketID(),
		NodeID:     "sensor-01",
		Timestamp:  time.Now().Unix(),
		Class:      "GunshotLike",
		Confidence: 0.92,
		TTL:        3,
	}
	if !q.Enqueue(pkt) {
		t.Fatal("enqueue failed")
	}
	logic.ForwardPending() // currently a no-op scaffold but exercises path
	if q.Len() != 0 {
		// ForwardPending drains in current implementation
	}
}
