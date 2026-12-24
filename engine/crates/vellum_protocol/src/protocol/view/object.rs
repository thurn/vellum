//! One object as a view, a table and a script share it.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ObjectRecord;

/// One object of a view, with its identity only if the viewer knows it: a shared
/// [`ObjectRecord`], which its fields are read from.
///
/// Most objects are the same from one view to the next, and a view's objects are kept again in
/// the table each script starts from, the table it ends at and the steps between. So a clone
/// shares the record, two clones compare equal without reading it, and a change to one copies
/// the record first if anything else holds it. On the wire it is the record alone.
#[derive(Clone)]
pub struct ObjectView(Arc<ObjectRecord>);

impl ObjectView {
    /// Whether the two hold one record, not two that say the same.
    #[must_use]
    pub fn shares(&self, other: &ObjectView) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The record, copied if anything else holds it: what a new object is written from, as
    /// `ObjectRecord { zone, ..object.into_record() }`.
    #[must_use]
    pub fn into_record(self) -> ObjectRecord {
        Arc::unwrap_or_clone(self.0)
    }
}

impl From<ObjectRecord> for ObjectView {
    fn from(record: ObjectRecord) -> Self {
        Self(Arc::new(record))
    }
}

impl ObjectView {
    /// The name its card is found by, to draw it: its own, or for a Room with both doors locked,
    /// which has no name, its left half's.
    #[must_use]
    pub fn printed_name(&self) -> Option<&str> {
        let door = || self.doors.as_ref().map(|doors| doors.left.name.as_str());
        self.name.as_deref().or_else(door)
    }
}

impl Deref for ObjectView {
    type Target = ObjectRecord;

    fn deref(&self) -> &ObjectRecord {
        &self.0
    }
}

impl DerefMut for ObjectView {
    fn deref_mut(&mut self) -> &mut ObjectRecord {
        Arc::make_mut(&mut self.0)
    }
}

impl PartialEq for ObjectView {
    fn eq(&self, other: &Self) -> bool {
        self.shares(other) || self.0 == other.0
    }
}

impl std::fmt::Debug for ObjectView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for ObjectView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ObjectView {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ObjectRecord::deserialize(deserializer).map(Self::from)
    }
}
