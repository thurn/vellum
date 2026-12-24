// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Ammit {2}{B}
//! Creature — Crocodile Demon, 4/3
//!
//! Lifelink
//! When this creature enters, put a -1/-1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 2132b2cfccfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulAmmit
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
