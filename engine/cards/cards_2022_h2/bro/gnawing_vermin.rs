// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnawing Vermin {B}
//! Creature — Rat, 1/1
//!
//! When this creature enters, target player mills two cards.
//! When this creature dies, target creature you don't control gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread b186e11f4c95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnawingVermin
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
