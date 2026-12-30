// Generated from the card store by `just card header`: notes go below the end marker.
//! Solfatara {2}{R}
//! Instant
//!
//! Target player can't play lands this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Solfatara
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::PlayLands,
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
