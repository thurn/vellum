//! The shield of "Prevent all damage that would be dealt to you and planeswalkers you control this
//! turn by sources you don't control", whose spell deals back what it prevents
//! ([`ShieldFilter::Reflects`]).
//!
//! Implements: none. The parent module declares the rules of shields.

use vellum_card::AbilityIx;

use super::shield_you;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{FilterAt, ReflectRider, Shield, ShieldFilter, ShieldLimit, ShieldScope};

/// Starts one shield on the controller for damage to them and to the permanents of the filter
/// `written` on the spell. One shield covers both, so all that one source would deal to them at one
/// time is one amount for the ability `then`.
#[cold]
#[inline(never)]
pub(super) fn shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    written: FilterAt,
    then: AbilityIx,
) -> Result<Outcome<L>, Stop> {
    let Some(spell) = run.resolution().entry.spell() else {
        return Ok(Outcome::NOTHING);
    };
    let shield = Shield {
        limit: ShieldLimit::All,
        scope: ShieldScope::To,
        filter: ShieldFilter::Reflects(ReflectRider {
            spell,
            face: written.face,
            ability: then,
            words: written.words,
            instruction: written.instruction,
        }),
    };
    shield_you(run, shield)
}
