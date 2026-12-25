// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Outfitter {W}{W}
//! Creature — Kor Soldier, 2/2
//!
//! When this creature enters, you may attach target Equipment you control to target creature you
//! control.
// End of the generated card header.
// Provisional (unread 674e76a5ccd8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorOutfitter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&may(you(), &attach(target(), nth_target(1))))])
    .card();
