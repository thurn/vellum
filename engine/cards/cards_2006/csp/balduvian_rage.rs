// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Rage {X}{R}
//! Instant
//!
//! Target attacking creature gets +X/+0 until end of turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 7ca8d60a4e97, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianRage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
