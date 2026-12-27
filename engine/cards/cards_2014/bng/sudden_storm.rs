// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Storm {3}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controllers' next untap
//! steps. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            scry(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .says_each_controller()
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
