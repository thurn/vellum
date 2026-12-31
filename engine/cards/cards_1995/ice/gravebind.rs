// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravebind {B}
//! Instant
//!
//! Target creature can't be regenerated this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravebind
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Regenerate(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
