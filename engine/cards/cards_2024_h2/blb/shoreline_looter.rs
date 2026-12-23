// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoreline Looter {1}{U}
//! Creature — Rat Rogue, 1/1
//!
//! This creature can't be blocked.
//! Threshold — Whenever this creature deals combat damage to a player, draw a card. Then discard a
//! card unless there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);
pub static CARD: CardDef = Printed::ShorelineLooter
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            draw(you(), 1),
            if_then(Condition::Not(&THRESHOLD), &discard(you(), 1)),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
