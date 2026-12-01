//! Dependency-free incremental tail projection. No full transcript reads.
use std::collections::{HashMap, HashSet, VecDeque};

pub const PREVIEW_TEXT_LIMIT: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedPreview {
    pub conversation_id: i32,
    pub text: String,
    pub revision: u64,
    pub kind: &'static str,
    pub stream_id: u64,
    pub offset: u64,
    pub active: bool,
}

struct Entry {
    value: ProjectedPreview,
    pending_space: bool,
    reset_on_text: bool,
    terminal: bool,
    dirty: bool,
    source: String,
}

#[derive(Default)]
pub struct PreviewProjection {
    entries: HashMap<i32, Entry>,
    revision: u64,
    pins: HashMap<i32, usize>,
}

#[derive(Clone, Copy)]
pub struct PreviewFragment<'a> {
    pub kind: &'static str,
    pub source: &'a str,
    pub label: &'a str,
    pub text: &'a str,
    pub chunk: bool,
}

impl PreviewProjection {
    #[cfg(test)]
    pub fn append(&mut self, id: i32, text: &str) {
        self.fragment(
            id,
            PreviewFragment {
                kind: "text",
                source: "main",
                label: "",
                text,
                chunk: true,
            },
        );
    }

    /// Chunks share a source; notices are separated even within the same source.
    pub fn fragment(&mut self, id: i32, fragment: PreviewFragment<'_>) {
        let PreviewFragment {
            kind,
            source,
            label,
            text,
            chunk,
        } = fragment;
        if id <= 0 || text.is_empty() {
            return;
        }
        let has_text = text.chars().any(|c| !c.is_whitespace() && !c.is_control());
        if !has_text {
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.pending_space = true;
            }
            return;
        }
        let entry = self.entries.entry(id).or_insert_with(|| Entry {
            value: ProjectedPreview {
                conversation_id: id,
                text: String::new(),
                revision: 0,
                kind,
                stream_id: self.revision + 1,
                offset: 0,
                active: true,
            },
            pending_space: false,
            reset_on_text: false,
            terminal: false,
            dirty: false,
            source: String::new(),
        });
        if entry.reset_on_text {
            entry.value.text.clear();
            entry.value.offset = 0;
            entry.value.stream_id = self.revision + 1;
            entry.source.clear();
            entry.pending_space = false;
        }
        entry.reset_on_text = false;
        entry.terminal = false;
        let boundary = !chunk || entry.source != source || entry.value.kind != kind;
        let prefix = if boundary {
            format!(
                "{}{}",
                if entry.value.text.is_empty() {
                    ""
                } else {
                    " · "
                },
                label
            )
        } else {
            String::new()
        };
        let mut tail: VecDeque<_> = entry.value.text.chars().collect();
        for ch in prefix.chars().chain(text.chars()) {
            if ch.is_whitespace() {
                entry.pending_space = true;
            } else if !ch.is_control() {
                if entry.pending_space && !tail.is_empty() {
                    tail.push_back(' ');
                    entry.value.offset += 1;
                }
                entry.pending_space = false;
                tail.push_back(ch);
                entry.value.offset += 1;
                while tail.len() > PREVIEW_TEXT_LIMIT {
                    tail.pop_front();
                }
            }
        }
        entry.value.text = tail.into_iter().collect::<String>().trim_start().to_owned();
        entry.source = source.chars().take(160).collect();
        entry.value.kind = kind;
        entry.value.active = true;
        // The tail can be byte-identical for repeated tokens: the cursor must still advance.
        self.revision += 1;
        entry.value.revision = self.revision;
        entry.dirty = true;
    }

    pub fn begin_turn(&mut self, id: i32) {
        self.set_active(id, true);
    }

    pub fn end_turn(&mut self, id: i32) {
        self.set_active(id, false);
    }

    pub fn set_active(&mut self, id: i32, active: bool) {
        if let Some(entry) = self.entries.get_mut(&id) {
            if entry.value.active != active {
                self.revision += 1;
                entry.value.revision = self.revision;
                entry.value.active = active;
                entry.dirty = true;
            }
            if !active {
                entry.reset_on_text = true;
            }
            entry.terminal = !active;
        }
    }

    pub fn changes(&self, ids: &[i32], since: u64) -> (u64, Vec<ProjectedPreview>) {
        let mut seen = HashSet::new();
        let rows = ids
            .iter()
            .filter(|id| seen.insert(**id))
            .filter_map(|id| self.entries.get(id))
            .filter(|entry| entry.value.revision > since)
            .map(|entry| entry.value.clone())
            .collect();
        (self.revision, rows)
    }

    pub fn dirty(&self) -> Vec<ProjectedPreview> {
        self.entries
            .values()
            .filter(|entry| entry.dirty)
            .map(|entry| entry.value.clone())
            .collect()
    }

    pub fn pin(&mut self, ids: &[i32]) {
        for id in ids {
            *self.pins.entry(*id).or_default() += 1;
        }
    }

    pub fn unpin(&mut self, ids: &[i32]) {
        for id in ids {
            if let Some(count) = self.pins.get_mut(id) {
                *count -= 1;
                if *count == 0 {
                    self.pins.remove(id);
                }
            }
        }
    }

    pub fn acknowledge(&mut self, persisted: &[ProjectedPreview], idle_limit: usize) {
        for value in persisted {
            if let Some(entry) = self.entries.get_mut(&value.conversation_id) {
                if entry.value.revision == value.revision {
                    entry.dirty = false;
                }
            }
        }
        let mut idle: Vec<_> = self
            .entries
            .values()
            .filter(|entry| {
                entry.terminal
                    && !entry.dirty
                    && !self.pins.contains_key(&entry.value.conversation_id)
            })
            .map(|entry| (entry.value.revision, entry.value.conversation_id))
            .collect();
        idle.sort_unstable();
        let evict = idle.len().saturating_sub(idle_limit);
        for (_, id) in idle.into_iter().take(evict) {
            self.entries.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_text_advances_even_when_the_bounded_tail_is_identical() {
        let mut p = PreviewProjection::default();
        p.append(1, &"a".repeat(128));
        let cursor = p.changes(&[1], 0).0;
        p.append(1, "a");
        assert_eq!(p.changes(&[1], cursor).1.len(), 1);
    }
    #[test]
    fn coalesces_latest_values_and_scopes_revisions() {
        let mut p = PreviewProjection::default();
        p.append(1, "first");
        p.append(2, "other");
        p.append(1, " last");
        let (revision, rows) = p.changes(&[1], 0);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].text, "first last");
        assert!(p.changes(&[1], revision).1.is_empty());
        assert_eq!(p.changes(&[2], 0).1[0].text, "other");
    }
    #[test]
    fn bounds_unicode_and_preserves_delta_whitespace() {
        let mut p = PreviewProjection::default();
        p.append(1, &"中".repeat(200));
        p.append(1, "\n ");
        p.append(1, "hello\tworld");
        let rows = p.changes(&[1], 0).1;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].text.chars().count(), 128);
        assert!(rows[0].text.ends_with(" hello world"));
    }
    #[test]
    fn completion_retains_text_and_the_next_turn_replaces_it() {
        let mut p = PreviewProjection::default();
        p.append(1, "finished");
        let revision = p.changes(&[1], 0).0;
        p.end_turn(1);
        p.append(1, "  ");
        assert_eq!(p.changes(&[1], 0).1[0].text, "finished");
        assert_eq!(p.changes(&[1], revision).1[0].text, "finished");
        assert!(!p.changes(&[1], revision).1[0].active);
        p.append(1, "next");
        assert_eq!(p.changes(&[1], revision).1[0].text, "next");
    }
    #[test]
    fn persistence_acknowledgement_does_not_drop_newer_changes() {
        let mut p = PreviewProjection::default();
        p.append(1, "before");
        let flushing = p.dirty();
        p.append(1, " after");
        p.acknowledge(&flushing, 0);
        assert_eq!(p.dirty()[0].text, "before after");
    }

    #[test]
    fn idle_eviction_is_bounded_and_never_evicts_a_visible_subscription() {
        let mut p = PreviewProjection::default();
        p.pin(&[1]);
        for id in 1..=10 {
            p.append(id, "final");
            p.end_turn(id);
        }
        p.acknowledge(&p.dirty(), 2);
        assert_eq!(p.entries.len(), 3);
        assert_eq!(p.changes(&[1], 0).1[0].text, "final");
        p.unpin(&[1]);
        p.acknowledge(&[], 2);
        assert_eq!(p.entries.len(), 2);
        assert!(p.changes(&[1], 0).1.is_empty());
    }
    #[test]
    fn duplicate_prompting_status_does_not_reset_a_streaming_reply() {
        let mut p = PreviewProjection::default();
        p.append(1, "first");
        p.begin_turn(1);
        p.append(1, " next");
        assert_eq!(p.changes(&[1], 0).1[0].text, "first next");
    }
}
