// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Rend {1}{B}
//! Instant
//!
//! Destroy target creature if it's white. A creature destroyed this way can't be regenerated.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SoulRend
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Colors(Colors::WHITE),
                    ),
                    &destroy_without_regeneration(target()),
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
