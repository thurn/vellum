// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, the Hate-Twisted {3}{B}{B}
//! Legendary Planeswalker — Nixilis, loyalty 5
//!
//! Whenever an opponent draws a card, Ob Nixilis deals 1 damage to that player.
//! −2: Destroy target creature. Its controller draws two cards.
// End of the generated card header.
// Provisional (unread 245a8a8ad868, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObNixilisTheHateTwisted
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&deal_damage_to(that_player(), 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                draw(controller_of(target()), 2),
            ])),
    ])
    .card();
