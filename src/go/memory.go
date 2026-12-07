package grant

import (
	"context"
	"sync"
)

// MemoryStore is an in-memory Store for tests and prototypes.
type MemoryStore struct {
	mu   sync.RWMutex
	rows []Assignment
}

func (m *MemoryStore) Assignments(_ context.Context, userID string) ([]Assignment, error) {
	m.mu.RLock()
	defer m.mu.RUnlock()

	var out []Assignment
	for _, a := range m.rows {
		if a.UserID == userID {
			out = append(out, a)
		}
	}
	return out, nil
}

func (m *MemoryStore) Insert(_ context.Context, a Assignment) error {
	m.mu.Lock()
	defer m.mu.Unlock()

	for _, r := range m.rows {
		if same(r, a) {
			return nil
		}
	}
	m.rows = append(m.rows, a)
	return nil
}

func (m *MemoryStore) Delete(_ context.Context, a Assignment) error {
	m.mu.Lock()
	defer m.mu.Unlock()

	kept := m.rows[:0]
	for _, r := range m.rows {
		if !same(r, a) {
			kept = append(kept, r)
		}
	}
	m.rows = kept
	return nil
}

// Len returns the number of stored assignments.
func (m *MemoryStore) Len() int {
	m.mu.RLock()
	defer m.mu.RUnlock()
	return len(m.rows)
}

func same(a, b Assignment) bool {
	return a.UserID == b.UserID && a.Role == b.Role && sameScope(a.Scope, b.Scope)
}
