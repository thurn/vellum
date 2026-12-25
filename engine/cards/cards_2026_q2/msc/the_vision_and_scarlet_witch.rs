// Generated from the card store by `just card header`: notes go below the end marker.
//! The Vision and Scarlet Witch {2}{R}{R}
//! Legendary Artifact Creature — Mutant Hero, 3/3
//!
//! Flying
//! Whenever you cast a spell, add {R} and put a +1/+1 counter on The Vision and Scarlet Witch.
// End of the generated card header.
// Provisional (unread a62ba69e89f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheVisionAndScarletWitch
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
