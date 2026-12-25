// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Blow {1}{W}
//! Instant
//!
//! Target creature gains first strike until end of turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread ee756c4742be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningBlow
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
