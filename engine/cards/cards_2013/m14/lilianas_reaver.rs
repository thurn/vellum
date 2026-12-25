// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Reaver {2}{B}{B}
//! Creature — Zombie, 4/3
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, that player discards a card and you
//! create a tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread a95a6a24bc0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Liliana's Reaver
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::LilianasReaver
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            discard(that_player(), 1),
            create_tapped_tokens(you(), &ZOMBIE, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&ZOMBIE]);
