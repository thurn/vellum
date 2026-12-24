// Generated from the card store by `just card header`: notes go below the end marker.
//! Gateway Sneak {2}{U}
//! Creature — Vedalken Rogue, 1/3
//!
//! Whenever a Gate you control enters, this creature can't be blocked this turn.
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Gate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GatewaySneak
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
