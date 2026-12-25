// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Squad {2}{W}{B}
//! Creature — Human Warlock, 0/0
//!
//! Deathtouch
//! This creature enters with two +1/+1 counters on it.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (unread 76a6bd439c46, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulSquad
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
