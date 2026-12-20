// Generated from the card store by `just card header`: notes go below the end marker.
//! Rook Turret {3}{U}
//! Artifact Creature — Construct, 3/3
//!
//! Flying
//! Whenever another artifact you control enters, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Phase draft 3418f809f0fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RookTurret
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
