package dtn

import "testing"

func TestEnvelopeTypes(t *testing.T) {
	if MsgEvent == 0 || MsgAck == 0 {
		t.Fatal("message types should be non-zero")
	}
}

func TestNewPacketIDUnique(t *testing.T) {
	a := NewPacketID()
	b := NewPacketID()
	if a == b {
		t.Fatal("packet IDs should differ")
	}
}
