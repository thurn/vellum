// Generated from the card store by `just card header`: notes go below the end marker.
//! Kruin Striker {1}{R}
//! Creature — Human Warrior, 2/1
//!
//! Whenever another creature you control enters, this creature gets +1/+0 and gains trample until
//! end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread a01fa0955970, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KruinStriker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
