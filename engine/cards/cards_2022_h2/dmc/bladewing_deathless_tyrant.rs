// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladewing, Deathless Tyrant {5}{B}{R}
//! Legendary Creature — Dragon Skeleton, 6/6
//!
//! Flying, haste
//! Whenever Bladewing deals combat damage to a player or planeswalker, for each creature card in
//! your graveyard, create a 2/2 black Zombie Knight creature token with menace.
// End of the generated card header.
// Provisional (unread ee1cb4f35076, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bladewing, Deathless Tyrant
static ZOMBIE_KNIGHT: CardDef = Token::ZombieKnightToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::BladewingDeathlessTyrant
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER).effect(
            &create_tokens_arriving(
                you(),
                &ZOMBIE_KNIGHT,
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE_KNIGHT]);
