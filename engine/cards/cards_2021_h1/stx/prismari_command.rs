// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Command {1}{U}{R}
//! Instant
//!
//! Choose two —
//! • Prismari Command deals 2 damage to any target.
//! • Target player draws two cards, then discards two cards.
//! • Target player creates a Treasure token.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PrismariCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&deal_damage_to_any_target(2), &[TargetSpec::any_target()]),
            Mode::new(
                &sequence(&[draw(target_player(), 2), discard(target_player(), 2)]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &create_tokens(target_player(), &TREASURE, 1),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
