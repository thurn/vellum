// Generated from the card store by `just card header`: notes go below the end marker.
//! Strong, the Brutish Thespian {4}{G}{G}
//! Legendary Creature — Mutant Berserker, 7/7
//!
//! Ward {2}
//! Enrage — Whenever Strong is dealt damage, you get three rad counters and put three +1/+1
//! counters on Strong.
//! You gain life rather than lose life from radiation.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongTheBrutishThespian
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .enrage()
            .effect(&sequence(&[
                add_player_counters(you(), CounterKind::Rad, 3),
                add_counters(this(), CounterKind::PlusOne, 3),
            ])),
        Ability::replacing(&Replacement::GAINS_LIFE_FROM_RADIATION),
    ])
    .wordings(&[Wording::of(1)
        .says_you_at(&[0])
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
