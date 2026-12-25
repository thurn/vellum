// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Unsealing {2}{U}
//! Enchantment
//!
//! Devoid (This card has no color.)
//! Whenever you cast a creature spell with mana value 4, 5, or 6, create two 0/1 colorless Eldrazi
//! Spawn creature tokens with "Sacrifice this token: Add {C}."
//! Whenever you cast a creature spell with mana value 7 or greater, draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const MIDDLING: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[creature(), mana_value_at_least(4), mana_value_at_most(6)]),
);
const HUGE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[creature(), mana_value_at_least(7)]),
);

pub static CARD: CardDef = Printed::KozileksUnsealing
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&MIDDLING).effect(&create_tokens(you(), &ELDRAZI_SPAWN, 2)),
        Ability::triggered(&HUGE).effect(&draw(you(), 3)),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
