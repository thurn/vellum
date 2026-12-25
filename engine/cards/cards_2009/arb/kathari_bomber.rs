// Generated from the card store by `just card header`: notes go below the end marker.
//! Kathari Bomber {1}{B}{R}
//! Creature — Bird Shaman, 2/2
//!
//! Flying
//! When this creature deals combat damage to a player, create two 1/1 red Goblin creature tokens
//! and sacrifice this creature.
//! Unearth {3}{B}{R} ({3}{B}{R}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread cbc1e76caef7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kathari Bomber
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::KathariBomber
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                create_tokens(you(), &GOBLIN, 2),
                sacrifice(this()),
            ])),
        Ability::unearth(mana("{3}{B}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&GOBLIN]);
