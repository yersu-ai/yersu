//! In-memory grow log. Persistent storage comes later.

use crate::entry::Entry;

/// Why a journal operation failed.
#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("duplicate entry id: {0}")]
    DuplicateId(String),
}

/// Grow log kept in memory; persistent storage comes later.
#[derive(Debug, Default)]
pub struct Journal {
    entries: Vec<Entry>,
}

impl Journal {
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an entry, rejecting duplicate ids.
    pub fn append(&mut self, entry: Entry) -> Result<(), JournalError> {
        if self.entries.iter().any(|e| e.id == entry.id) {
            return Err(JournalError::DuplicateId(entry.id));
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn for_subject(&self, subject: &str) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(move |e| e.subject == subject)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Journal, JournalError};
    use crate::entry::{Entry, Event};

    fn entry(id: &str) -> Entry {
        Entry {
            schema_version: 1,
            id: id.into(),
            subject: "balcony-tomato-1".into(),
            pack: None,
            recorded_at: "2026-05-01T09:00:00+03:00".into(),
            event: Event::Watering { amount_ml: None },
            note: None,
        }
    }

    #[test]
    fn duplicate_id_is_rejected() {
        let mut journal = Journal::new();
        journal.append(entry("e-1")).unwrap();
        let err = journal.append(entry("e-1")).unwrap_err();
        assert!(matches!(err, JournalError::DuplicateId(id) if id == "e-1"));
        assert_eq!(journal.entries().len(), 1);
    }

    #[test]
    fn for_subject_filters_entries() {
        let mut journal = Journal::new();
        journal.append(entry("e-1")).unwrap();
        let mut other = entry("e-2");
        other.subject = "balcony-pepper-1".into();
        journal.append(other).unwrap();
        let ids: Vec<&str> = journal
            .for_subject("balcony-tomato-1")
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(ids, vec!["e-1"]);
    }
}
