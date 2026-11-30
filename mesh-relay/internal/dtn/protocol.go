package dtn

// Simple peer protocol messages (metadata only).
// Designed for low-bandwidth LoRa-class links.

type MsgType uint8

const (
	MsgEvent     MsgType = 1
	MsgAck       MsgType = 2
	MsgHello     MsgType = 3
	MsgCustody   MsgType = 4
)

type Envelope struct {
	Type     MsgType
	PacketID uint64
	Payload  []byte // marshaled EventPacket or empty
}

// Peer is a minimal interface for the radio / link layer.
type Peer interface {
	Send(env Envelope) error
	// Receive would be handled by a listener goroutine
}

// RelayLogic performs store-and-forward with optional custody.
type RelayLogic struct {
	Q     *Queue
	Self  string // node ID
	Peers []Peer
}

func (r *RelayLogic) HandleIncoming(env Envelope) {
	switch env.Type {
	case MsgEvent:
		// Deserialize payload into EventPacket, enqueue, optionally ACK / take custody
		// Scaffold: assume payload handling is done by caller for now
	case MsgAck:
		// Mark packet as delivered if we were waiting
	case MsgHello:
		// Neighbor discovery / topology hint
	case MsgCustody:
		// Custody acceptance / refusal
	}
}

func (r *RelayLogic) ForwardPending() {
	for {
		p := r.Q.Dequeue()
		if p == nil {
			return
		}
		// Broadcast or unicast toward known gateway direction
		// Scaffold only
	}
}
