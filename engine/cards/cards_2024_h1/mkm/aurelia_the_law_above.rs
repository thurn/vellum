// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurelia, the Law Above {3}{R}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying, vigilance, haste
//! Whenever a player attacks with three or more creatures, you draw a card.
//! Whenever a player attacks with five or more creatures, Aurelia deals 3 damage to each of your
//! opponents and you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AureliaTheLawAbove
    .keywords(
        Keywords::FLYING
            .union(Keywords::VIGILANCE)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::EachPlayer,
            creature(),
            Declared::at_least(3),
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::attack_with(
            Players::EachPlayer,
            creature(),
            Declared::at_least(5),
        ))
        .effect(&sequence(&[
            deal_damage_to(each_opponent(), 3),
            gain_life(you(), 3),
        ])),
    ])
    .card();
