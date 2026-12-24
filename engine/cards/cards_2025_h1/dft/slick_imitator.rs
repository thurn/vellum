// Generated from the card store by `just card header`: notes go below the end marker.
//! Slick Imitator {1}{U}
//! Creature — Ooze, 1/3
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — {1}, Sacrifice this creature: Copy target spell you control. You may choose new
//! targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlickImitator
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
                .target(&TargetSpec::one(TargetKind::Spell, yours()))
                .effect(&copy_spell(target())),
        ),
    ])
    .card();
