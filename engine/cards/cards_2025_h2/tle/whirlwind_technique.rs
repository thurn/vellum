// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind Technique {4}{U}{U}
//! Instant — Lesson
//!
//! Target player draws two cards, then discards a card.
//! Airbend up to two target creatures. (To airbend a creature, exile it. While it's exiled, its
//! owner may cast it for {2} rather than its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindTechnique
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(2, TargetKind::Permanent, creature()),
        ])
        .effect(&sequence(&[
            draw(target_player(), 2),
            discard(target_player(), 1),
            airbend(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
