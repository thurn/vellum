// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar, the Drifting Death {4}{U}{B}
//! Legendary Creature — Dragon, 3/7
//!
//! Flying, hexproof
//! Whenever a Dragon you control attacks, creatures defending player controls get -1/-1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread f8526744aed4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SilumgarTheDriftingDeath
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
