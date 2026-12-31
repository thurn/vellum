// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophecy {W}
//! Sorcery
//!
//! Reveal the top card of target opponent's library. If it's a land, you gain 1 life. Then that
//! player shuffles.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prophecy
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(top_of_library(&target_player(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::LAND)),
                    &gain_life(you(), 1),
                ),
                shuffle(target_player()),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
