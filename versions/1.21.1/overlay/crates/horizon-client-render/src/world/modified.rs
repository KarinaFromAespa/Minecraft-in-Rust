//! `LevelChunk.markUnsaved` and `ChunkMap`'s per-tick save scan, 1.21.1 form.
//!
//! 1.21.1 has no `saveChunksEagerly`, no `chunksToEagerlySave` set and no
//! cap on in-flight chunk writes: those arrived in 1.21.2 (`ChunkMap` gained
//! `saveChunksEagerly(BooleanSupplier)`, `setChunkUnsaved`, the
//! `chunksToEagerlySave` set, `activeChunkWrites` and
//! `MAX_ACTIVE_CHUNK_WRITES`). In 1.21.1 the per-tick save is the tail of
//! `processUnloads` (called from `tick(BooleanSupplier)`): it scans
//! `visibleChunkMap` in insertion order and calls `saveChunkIfNeeded` on
//! each holder until 20 chunks are saved or the tick runs out of time.
//! `saveChunkIfNeeded` saves only a chunk past its 10 s cooldown
//! (`chunkSaveCooldowns`, `now + 10000` on a successful save), and
//! `saveAllChunks(false)` calls `saveChunkIfNeeded` on every visible holder
//! (no 20-cap, no time check) without clearing cooldowns first.
//! Unloading a chunk forgets its cooldown entry. The scan order here is
//! first-mark order: the client's stand-in for the visible map's insertion
//! order, since a chunk's slot does not move when it is re-marked — only an
//! unload drops it, and a reload takes a fresh slot at the back.
use crate::fast_hash::{FxHashMap, FxHashSet};
use std::{
    collections::BTreeMap,
    ops::Deref,
    time::{Duration, Instant},
};

type Key = (i32, i32);
const COOLDOWN: Duration = Duration::from_millis(10_000);

#[derive(Default)]
pub struct ModifiedChunks {
    dirty: FxHashSet<Key>,
    // Scan order. Entries survive a save: a chunk keeps its slot when it is
    // re-marked, and is dropped only when it unloads.
    order: BTreeMap<u64, Key>,
    queued: FxHashMap<Key, u64>,
    sequence: u64,
    next_save: FxHashMap<Key, Instant>,
}
impl Deref for ModifiedChunks {
    type Target = FxHashSet<Key>;
    fn deref(&self) -> &Self::Target {
        &self.dirty
    }
}
impl IntoIterator for ModifiedChunks {
    type Item = Key;
    type IntoIter = std::collections::hash_set::IntoIter<Key>;
    fn into_iter(self) -> Self::IntoIter {
        self.dirty.into_iter()
    }
}
impl ModifiedChunks {
    pub fn insert(&mut self, key: Key) -> bool {
        let changed = self.dirty.insert(key);
        if !self.queued.contains_key(&key) {
            self.sequence += 1;
            self.order.insert(self.sequence, key);
            self.queued.insert(key, self.sequence);
        }
        changed
    }
    pub fn extend(&mut self, keys: impl IntoIterator<Item = Key>) {
        for key in keys {
            self.insert(key);
        }
    }
    pub fn remove(&mut self, key: &Key) -> bool {
        self.dirty.remove(key)
    }
    pub fn drain(&mut self) -> impl Iterator<Item = Key> + '_ {
        self.dirty.drain()
    }
    /// Like `drain`: scan entries of chunks no longer dirty stay in place
    /// until the chunk unloads, including cooled-down ones.
    pub fn clear(&mut self) {
        self.dirty.clear();
    }
    /// Whether the chunk is past its save cooldown (`saveChunkIfNeeded`'s
    /// `chunkSaveCooldowns` lookup, defaulting to "no cooldown").
    pub fn save_due(&self, key: &Key, now: Instant) -> bool {
        self.next_save.get(key).is_none_or(|&at| now >= at)
    }
    /// `ChunkMap.scheduleUnload`: forget the cooldown and the scan slot,
    /// including clean chunks. A reload takes a fresh slot at the back.
    pub fn unloaded(&mut self, key: &Key) {
        self.next_save.remove(key);
        if let Some(sequence) = self.queued.remove(key) {
            self.order.remove(&sequence);
        }
    }
    /// `ChunkMap.saveAllChunks(false)`: only chunks past their cooldown are
    /// written, and only those start a fresh cooldown. Cooldowns are NOT
    /// cleared first (1.21.2 clears `nextChunkSaveTime` before saving).
    pub fn autosaved(&mut self, keys: &[Key], now: Instant) {
        for &key in keys {
            if self.save_due(&key, now) {
                self.next_save.insert(key, now + COOLDOWN);
            }
        }
    }
    /// `ChunkMap.processUnloads`' per-tick scan: at most 20 saves, checking
    /// `has_time` before EACH candidate; there is no in-flight-writes cap
    /// in 1.21.1. Clean or unloaded chunks are skipped in scan order without
    /// losing their slot; a failed save stays dirty without a fresh
    /// cooldown, and is retried on the next tick.
    pub fn save_eagerly(
        &mut self,
        now: Instant,
        mut has_time: impl FnMut() -> bool,
        mut loaded: impl FnMut(Key) -> bool,
        mut save: impl FnMut(Key) -> bool,
    ) {
        let mut saved = 0;
        for &key in self.order.values() {
            if saved == 20 || !has_time() {
                break;
            }
            if !loaded(key) || !self.dirty.contains(&key) {
                continue;
            }
            if self.save_due(&key, now) && save(key) {
                self.dirty.remove(&key);
                self.next_save.insert(key, now + COOLDOWN);
                saved += 1;
            }
        }
    }
}
