// Generated from the card store by `just card header`: notes go below the end marker.
//! Queza, Augur of Agonies {1}{W}{U}{B}
//! Legendary Creature — Octopus Advisor, 3/4
//!
//! Whenever you draw a card, target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 925815f75701, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuezaAugurOfAgonies
    .abilities(
        &[Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ]))],
    )
    .card();
