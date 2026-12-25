// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunting Sliver {3}{U}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control have "When this creature enters, goad target creature an opponent
//! controls." (Until your next turn, that creature attacks each combat if able and attacks a player
//! other than you if able.)
// End of the generated card header.
// Provisional (unread 6cd250fdc724, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TauntingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&goad(target()))])
    .card();
