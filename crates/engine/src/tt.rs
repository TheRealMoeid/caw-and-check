//! Bounded, fixed-size transposition table.
//!
//! Entries are indexed by the low bits of the Zobrist key and always verify the
//! full 64-bit key before use. Each table has a fixed allocation decided at
//! construction; search never resizes it. A generation counter makes the
//! contents of earlier searches logically stale without clearing the whole
//! allocation between moves.

use caw_and_check_core::position::Move;

/// What a stored score proves about the node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bound {
    /// Score is exact for the stored depth.
    Exact,
    /// True score is at least the stored score (beta cutoff).
    Lower,
    /// True score is at most the stored score (failed low).
    Upper,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct TTEntry {
    pub(crate) key: u64,
    pub(crate) best_move: Option<Move>,
    pub(crate) score: i32,
    pub(crate) depth: u8,
    pub(crate) halfmove_clock: u16,
    pub(crate) repetition_context: u64,
    pub(crate) bound: Bound,
    pub(crate) generation: u32,
    pub(crate) valid: bool,
}

impl Default for TTEntry {
    fn default() -> Self {
        Self {
            key: 0,
            best_move: None,
            score: 0,
            depth: 0,
            halfmove_clock: 0,
            repetition_context: 0,
            bound: Bound::Upper,
            generation: 0,
            valid: false,
        }
    }
}

/// Fixed-capacity transposition table.
#[derive(Debug, Clone)]
pub struct TranspositionTable {
    entries: Vec<TTEntry>,
    generation: u32,
    size_bytes: usize,
}

impl TranspositionTable {
    /// Allocates the largest power-of-two entry count that fits within
    /// `max_bytes`.
    ///
    /// A size of zero allocates no entries and effectively disables the table
    /// (useful for tests and benchmarks). The actual allocation is reported by
    /// [`TranspositionTable::size_bytes`].
    pub fn new(max_bytes: usize) -> Self {
        let entry_size = std::mem::size_of::<TTEntry>();
        let max_entries = max_bytes / entry_size.max(1);
        let entries_count = highest_power_of_two(max_entries);
        let entries = if entries_count == 0 {
            Vec::new()
        } else {
            vec![TTEntry::default(); entries_count]
        };
        let size_bytes = entries.len() * entry_size;
        Self {
            entries,
            generation: 0,
            size_bytes,
        }
    }

    /// Actual allocated size in bytes.
    pub const fn size_bytes(&self) -> usize {
        self.size_bytes
    }

    /// Number of slots in the table.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table has no slots.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Starts a new search generation.
    ///
    /// Existing slots stay in memory but no longer match probes.
    pub(crate) fn begin_search(&mut self) -> u32 {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            for entry in &mut self.entries {
                entry.valid = false;
            }
            self.generation = 1;
        }
        self.generation
    }

    /// Looks up an entry from the current generation and with the same key.
    pub(crate) fn probe(&self, key: u64, generation: u32) -> Option<&TTEntry> {
        let entries = &self.entries;
        if entries.is_empty() {
            return None;
        }
        let index = (key as usize) & (entries.len() - 1);
        let entry = &entries[index];
        if entry.valid && entry.generation == generation && entry.key == key {
            Some(entry)
        } else {
            None
        }
    }

    /// Stores an entry, replacing whatever occupied the indexed slot.
    ///
    /// Returns `false` when the table is disabled or an equal-key entry from
    /// this generation already holds a deeper search.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn store(
        &mut self,
        key: u64,
        depth: u8,
        score: i32,
        best_move: Option<Move>,
        bound: Bound,
        halfmove_clock: u32,
        repetition_context: u64,
        generation: u32,
    ) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        let index = (key as usize) & (self.entries.len() - 1);
        let entry = &mut self.entries[index];
        // Only replace an entry from this generation if the new search is at
        // least as deep; otherwise keep the deeper replacement. Slots from
        // older generations are always reusable.
        if entry.valid && entry.generation == generation && entry.key == key && depth < entry.depth
        {
            return false;
        }
        *entry = TTEntry {
            key,
            best_move,
            score,
            depth,
            halfmove_clock: halfmove_clock.min(u32::from(u16::MAX)) as u16,
            repetition_context,
            bound,
            generation,
            valid: true,
        };
        true
    }
}

fn highest_power_of_two(value: usize) -> usize {
    if value == 0 {
        0
    } else {
        1usize << (usize::BITS - 1 - value.leading_zeros())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_size_is_bounded_and_zero_disables_it() {
        let table = TranspositionTable::new(4 * 1024 * 1024);
        assert!(table.size_bytes() <= 4 * 1024 * 1024);
        assert!(table.size_bytes() > 4 * 1024 * 1024 / 2);
        assert!(table.len().is_power_of_two());

        let disabled = TranspositionTable::new(0);
        assert_eq!(disabled.size_bytes(), 0);
        assert!(disabled.is_empty());
    }

    #[test]
    fn probes_verify_generation_and_full_key() {
        let mut table = TranspositionTable::new(1024);
        let generation = table.begin_search();
        assert!(table.probe(0x1234, generation).is_none());
        table.store(0x1234, 3, 42, None, Bound::Exact, 7, 0xabcd, generation);
        let entry = table.probe(0x1234, generation).unwrap();
        assert_eq!(entry.depth, 3);
        assert_eq!(entry.score, 42);
        assert_eq!(entry.halfmove_clock, 7);
        assert_eq!(entry.repetition_context, 0xabcd);
        assert!(table.probe(0x1234, generation + 1).is_none());

        // A colliding index with a different full key must not match.
        let colliding_key = 0x1234u64 ^ (table.len() as u64);
        assert!(table.probe(colliding_key, generation).is_none());

        let next_generation = table.begin_search();
        assert!(table.probe(0x1234, next_generation).is_none());
    }

    #[test]
    fn equal_key_replacement_respects_depth_but_allows_other_contexts() {
        let mut table = TranspositionTable::new(1024);
        let generation = table.begin_search();
        assert!(table.store(0x99, 2, 10, None, Bound::Exact, 4, 0x1111, generation));
        // A shallower result from another repetition context must not evict
        // the deeper entry; the context is checked by the search, not here.
        assert!(!table.store(0x99, 1, 20, None, Bound::Exact, 4, 0x2222, generation));
        let kept = table.probe(0x99, generation).unwrap();
        assert_eq!(kept.depth, 2);
        assert_eq!(kept.repetition_context, 0x1111);

        // An equally deep result from another context replaces the slot.
        assert!(table.store(0x99, 2, 30, None, Bound::Lower, 4, 0x2222, generation));
        let replaced = table.probe(0x99, generation).unwrap();
        assert_eq!(replaced.score, 30);
        assert_eq!(replaced.repetition_context, 0x2222);
        assert_eq!(replaced.bound, Bound::Lower);
    }
}
