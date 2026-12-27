//! "For each attacking creature, its owner puts it on their choice of the top or bottom of
//! their library": the choice said of every permanent of a kind.

use crate::Zone;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::filters::Kind;

impl Ctx {
    /// The sentence where `objects` is every permanent a filter matches, and `None` of any
    /// other objects.
    pub(super) fn each_owner_chooses(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        else {
            return None;
        };
        // Only a creature can be attacking (CR 506.3).
        let mut noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        if filter == Filter::Attacking {
            "attacking creature".clone_into(&mut noun);
        }
        self.plural = false;
        self.other_subject = true;
        Some(format!(
            "for each {noun}, its owner puts it on their choice of the top or bottom of their \
             library"
        ))
    }
}
