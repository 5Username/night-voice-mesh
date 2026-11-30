package dtn

type MsgType uint8

const (
	MsgEvent   MsgType = 1
	MsgAck     MsgType = 2
	MsgHello   MsgType = 3
	MsgCustody MsgType = 4
)

type Envelope struct {
	Type     MsgType
	PacketID uint64
	Payload  []byte
}

type Peer interface {
	Send(env Envelope) error
}

type RelayLogic struct {
	Q     *Queue
	Self  string
	Peers []Peer
}

// HandleIncoming processes a received envelope.
func (r *RelayLogic) HandleIncoming(env Envelope) {
	switch env.Type {
	case MsgEvent:
		// Deserialize would happen here; for now caller supplies packet via Enqueue path
	case MsgAck:
		// ACK received — we can drop local custody copy if we were waiting
		r.Q.Ack(env.PacketID)
	case MsgHello:
		// Neighbor discovery
	case MsgCustody:
		// Peer accepted or refused custody
	}
}

// OfferCustody tries to transfer custody of a packet to a peer and waits for ACK conceptually.
func (r *RelayLogic) OfferCustody(p *EventPacket, peer Peer) error {
	p.ComputeScore()
	env := Envelope{Type: MsgCustody, PacketID: p.PacketID}
	return peer.Send(env)
}

// ForwardPending drains the queue, preferring higher-score packets, and increments hop count.
func (r *RelayLogic) ForwardPending() {
	// Simple strategy: dequeue and "send"; real version would sort by Score
	for {
		p := r.Q.Dequeue()
		if p == nil {
			return
		}
		p.HopCount++
		if p.TTL > 0 {
			p.TTL--
		}
		p.ComputeScore()
		// In real code: select best peer and call OfferCustody or Send MsgEvent
		_ = p
	}
}
