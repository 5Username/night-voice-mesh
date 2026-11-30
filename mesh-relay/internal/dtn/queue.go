package dtn

import (
	"sync"
	"time"
)

// Store-and-forward queue with simple TTL and duplicate suppression.
type Queue struct {
	mu      sync.Mutex
	items   []*EventPacket
maxSize int
	seen    map[uint64]time.Time // packet ID -> first seen
}

func NewQueue(maxSize int) *Queue {
	return &Queue{
		items:   make([]*EventPacket, 0, maxSize),
		maxSize: maxSize,
		seen:    make(map[uint64]time.Time),
	}
}

func (q *Queue) Enqueue(p *EventPacket) bool {
	q.mu.Lock()
	defer q.mu.Unlock()

	if _, exists := q.seen[p.PacketID]; exists {
		return false // duplicate
	}
	if len(q.items) >= q.maxSize {
		// Drop oldest
		q.items = q.items[1:]
	}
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
	p := q.items[0]
	q.items = q.items[1:]
	return p
}

func (q *Queue) Len() int {
	q.mu.Lock()
	defer q.mu.Unlock()
	return len(q.items)
}

// Periodic cleanup of seen map (call from a timer).
func (q *Queue) ForgetOld(maxAge time.Duration) {
	q.mu.Lock()
	defer q.mu.Unlock()
	cutoff := time.Now().Add(-maxAge)
	for id, t := range q.seen {
		if t.Before(cutoff) {
			delete(q.seen, id)
		}
	}
}
