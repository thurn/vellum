//! "If this creature would die, exile it instead": what becomes of a permanent instead of dying.

use super::happening::would_die;
use crate::continuous::Rewrite;
use crate::ids::Zone;

/// The clause of what `rewrite` does with `this` instead of its dying. `None` for a rewrite that is
/// worded elsewhere.
pub(super) fn this_dies(this: &str, rewrite: Rewrite) -> Option<String> {
    Some(match rewrite {
        Rewrite::ToZoneWithCounters(Zone::Exile, kind, n) => {
            let counters = super::super::arrival::render_counters(kind, n);
            format!("if {this} would die, instead exile it with {counters} on it")
        }
        // A card moved into a library without shuffling goes on top of it.
        Rewrite::ToZone(Zone::Library) => {
            format!("if {this} would die, put it on top of its owner's library instead")
        }
        Rewrite::ToZone(instead) => would_die(this, instead),
        Rewrite::ToLibraryBottom => {
            format!("if {this} would die, put it on the bottom of its owner's library instead")
        }
        Rewrite::ToHandRevealedUnplayable => format!(
            "if {this} would die, return it to its owner's hand instead. Until that player's \
                 next turn, that player plays with that card revealed in their hand and can't \
                 play it"
        ),
        Rewrite::MayToLibraryTop => format!(
            "if {this} would be put into a graveyard, you may put it on top of its owner's \
                 library instead"
        ),
        Rewrite::ExileAndTakeTurn => format!(
            "if {this} would be put into a graveyard from the battlefield, instead exile it \
                 and take an extra turn after this one"
        ),
        _ => return None,
    })
}
