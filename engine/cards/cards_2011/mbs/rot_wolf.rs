// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot Wolf {2}{G}
//! Creature — Phyrexian Wolf, 2/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Whenever a creature dealt damage by Rot Wolf this turn dies, you may draw a card.
// End of the generated card header.
// Provisional (unread 8f6d38dc7ad2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::RotWolf
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
