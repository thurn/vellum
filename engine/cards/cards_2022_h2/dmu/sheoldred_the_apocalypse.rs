// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred, the Apocalypse {2}{B}{B}
//! Legendary Creature — Phyrexian Praetor, 4/5
//!
//! Deathtouch
//! Whenever you draw a card, you gain 2 life.
//! Whenever an opponent draws a card, they lose 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheoldredTheApocalypse
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&gain_life(you(), 2)),
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&lose_life(that_player(), 2)),
    ])
    .card();
