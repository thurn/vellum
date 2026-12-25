// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Squid {1}{U}
//! Creature — Squid, 3/2
//!
//! Defender
//! Landfall — Whenever a land you control enters, this creature can attack this turn as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (unread 7e9782dbf15b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SkyclaveSquid
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        })])
    .card();
