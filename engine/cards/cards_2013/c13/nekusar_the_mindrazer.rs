// Generated from the card store by `just card header`: notes go below the end marker.
//! Nekusar, the Mindrazer {2}{U}{B}{R}
//! Legendary Creature — Zombie Wizard, 2/4
//!
//! At the beginning of each player's draw step, that player draws an additional card.
//! Whenever an opponent draws a card, Nekusar deals 1 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NekusarTheMindrazer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 1)),
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
