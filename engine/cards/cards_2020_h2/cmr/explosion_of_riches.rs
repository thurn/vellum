// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosion of Riches {5}{R}
//! Sorcery
//!
//! Draw a card, then each other player may draw a card. Whenever a card is drawn this way,
//! Explosion of Riches deals 5 damage to target opponent chosen at random from among your
//! opponents.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosionOfRiches
    .abilities(&[
        Ability::spell().effect(&draw_then_offer(Players::EachOther(&Players::You), 1)),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::opponent().at_random())
            .effect(&deal_damage_to(target_player(), 5)),
    ])
    .card();
