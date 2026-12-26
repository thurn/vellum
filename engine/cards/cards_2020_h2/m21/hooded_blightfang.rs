// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Blightfang {2}{B}
//! Creature — Snake, 1/4
//!
//! Deathtouch
//! Whenever a creature you control with deathtouch attacks, each opponent loses 1 life and you gain
//! 1 life.
//! Whenever a creature you control with deathtouch deals damage to a planeswalker, destroy that
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject, TriggerEvent};

const DEATHTOUCHER: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Keywords(Keywords::DEATHTOUCH),
]));

pub static CARD: CardDef = Printed::HoodedBlightfang
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, DEATHTOUCHER)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::triggered(&Trigger::deals_damage(
            DEATHTOUCHER,
            Dealing::Any,
            DealtTo::Permanent(&Filter::Types(Types::PLANESWALKER)),
        ))
        .effect(&destroy(that_card())),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Planeswalker))]),
    ])
    .card();
