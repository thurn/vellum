// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutalith Vortex Beast {4}{U}{R}
//! Creature — Mutant Beast, 6/6
//!
//! Trample
//! Warp Vortex — When this creature enters, flip a coin for each opponent you have. For each flip
//! you win, draw a card. For each flip you lose, this creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutalithVortexBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::flip_for_opponents(
            &Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
            &deal_damage_to(Players::Unpaid, 3),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Warp Vortex")])
    .card();
