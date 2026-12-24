// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Woodcrasher {4}{G}{G}
//! Creature — Beast, 4/4
//!
//! Landfall — Whenever a land you control enters, this creature gets +4/+4 and gains trample until
//! end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 0abc910f551d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BalothWoodcrasher
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[
            Modification::ModifyPt(4, 4),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
