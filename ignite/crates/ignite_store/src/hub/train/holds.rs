//! What keeps a train whose checks have all passed in its verifying phase. The verifier's
//! settling step tests it before it moves a train to `promoting`, and the alert for a finished
//! train that has not shipped names it.

use ignite_core::tipround::shared::train::{Disposition, Effect, OwedAdaptation, Record};
use rusqlite::Connection;

use super::{propagation, restoration, unfinished};
use crate::Result;

/// Everything the hub is waiting for before it can promote a train.
pub struct Holds {
    /// A push whose result no machine has confirmed. It holds a failing train too.
    pub push: Option<Effect>,
    /// The repair whose copy to the integration branch is next and still pending.
    pub copy: Option<Disposition>,
    /// Adaptations an earlier train owes that are still missing from this one.
    pub adaptations: Vec<OwedAdaptation>,
    /// Whether the integration branch still waits for a revert.
    pub revert: bool,
}

impl Holds {
    pub fn read(conn: &Connection, record: &Record) -> Result<Self> {
        Ok(Self {
            push: unfinished(conn, record.pin.train)?,
            copy: propagation::next(conn, record)?,
            adaptations: record
                .owed
                .iter()
                .filter(|owed| owed.is_open())
                .cloned()
                .collect(),
            revert: restoration::plan(conn, record.pin.train)?.pending_staging,
        })
    }

    /// Whether anything but an unfinished push holds back a train with no failure.
    pub fn promotion(&self) -> bool {
        self.copy.is_some() || !self.adaptations.is_empty() || self.revert
    }
}
