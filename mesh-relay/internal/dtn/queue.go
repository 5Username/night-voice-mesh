package dtn

import (
	"sync"
	"time"
)

type Queue struct {
	mu      sync.Mutex
	items   []*EventPacket
	maxSize int
	seen    map[uint64]time.Time
	pending map[uint64]bool // awaiting custody ACK
}

func NewQueue(maxSize int) *Queue {
	return &Queue{
		items:   make([]*EventPacket, 0, maxSize),
		maxSize: maxSize,
		seen:    make(map[uint64]time.Time),
		pending: make(map[uint64]bool),
	}
}

func (q *Queue) Enqueue(p *EventPacket) bool {
	q.mu.Lock()
	defer q.mu.Unlock()
	if _, exists := q.seen[p.PacketID]; exists {
		return false
	}
	if len(q.items) >= q.maxSize {
		q.items = q.items[1:]
	}
	p.ComputeScore()
	q.items = append(q.items, p)
	q.seen[p.PacketID] = time.Now()
	return true
}

func (q *Queue) Dequeue() *EventPacket {
	q.mu.Lock()
	defer q.mu.Unlock()
	if len(q.items) == 0 {
		return nil
	}
	// Prefer higher score (simple selection)
	bestIdx := 0
	for i := 1; i < len(q.items); i++ {
		if q.items[i].Score > q.items[bestIdx].Score {
			bestIdx = i
		}
	}
	p := q.items[bestIdx]
	q.items = append(q.items[:bestIdx], q.items[bestIdx+1:]...)
	return p
}

func (q *Queue) Ack(packetID uint64) {
	q.mu.Lock()
	defer q.mu.Unlock()
	delete(q.pending, packetID)
}

func (q *Queue) MarkPending(packetID uint64) {
	q.mu.Lock()
	defer q.mu.Unlock()
	q.pending[packetID] = true
}

func (q *Queue) Len() int {
	q.mu.Lock()
	defer q.mu.Unlock()
	return len(q.items)
}

func (q *Queue) ForgetOld(maxAge time.Duration) {
	q.mu.Lock()
	defer q.mu.Unlock()
	cutoff := time.Now().Add(-maxAge)
	for id, t := range q.seen {
		if t.Before(cutoff) {
			delete(q.seen, id)
			delete(q.pending, id)
		}
	}
}
