// Generated from the card store by `just card header`: notes go below the end marker.
//! Elas il-Kor, Sadistic Pilgrim {W}{B}
//! Legendary Creature — Phyrexian Kor Cleric, 2/2
//!
//! Deathtouch
//! Whenever another creature you control enters, you gain 1 life.
//! Whenever another creature you control dies, each opponent loses 1 life.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const OTHER_CREATURE: Subject = Subject::Another(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ElasIlKorSadisticPilgrim
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, OTHER_CREATURE))
            .effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, OTHER_CREATURE))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
