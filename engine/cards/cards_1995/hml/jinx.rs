// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinx {1}{U}
//! Instant
//!
//! Target land becomes the basic land type of your choice until end of turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 1c013de49bfe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jinx
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::Chosen {
                        kind: ChosenKind::BasicLandType,
                        set: true,
                    }],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
