// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormod, the Desecrator {3}{B}
//! Legendary Creature — Zombie Wizard, 4/2
//!
//! Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie creature
//! token.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread e1a875d52310, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tormod, the Desecrator
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::TormodTheDesecrator
    .abilities(&[
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&ZOMBIE]);
