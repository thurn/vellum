//! What [`crate::Filter::AttachedTo`] says of a noun: "attached to it", "attached to target
//! creature", "all permanents attached to creatures".

use super::{Ctx, Kind, Noun};
use crate::effect::Objects;
use crate::ids::Zone;

impl Ctx {
    /// Adds the host that the noun is attached to after it.
    pub(super) fn add_attached_to(&mut self, noun: &mut Noun, objects: Objects) {
        let host = self.host(objects);
        // Any one host is plural after a plural noun.
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            let many = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            noun.numbered_suffix(format!("attached to {host}"), format!("attached to {many}"));
        } else {
            noun.suffix(format!("attached to {host}"));
        }
    }
}
