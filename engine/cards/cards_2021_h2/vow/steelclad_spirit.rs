// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelclad Spirit {1}{U}
//! Creature — Spirit, 3/3
//!
//! Defender
//! Whenever an enchantment you control enters, this creature can attack this turn as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (unread eb1cfec1ff0d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SteelcladSpirit
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        })],
    )
    .card();
