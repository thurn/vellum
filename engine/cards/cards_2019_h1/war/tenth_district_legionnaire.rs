// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenth District Legionnaire {R}{W}
//! Creature — Human Soldier, 2/2
//!
//! Haste
//! Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then
//! scry 1.
// End of the generated card header.
// Provisional (unread a4deb94bb87d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenthDistrictLegionnaire
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
