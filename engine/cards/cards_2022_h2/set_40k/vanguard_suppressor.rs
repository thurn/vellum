// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard Suppressor {3}{U}
//! Creature — Astartes Warrior, 3/2
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Flying
//! Suppressing Fire — Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 642726ebf85d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanguardSuppressor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Suppressing Fire")])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
