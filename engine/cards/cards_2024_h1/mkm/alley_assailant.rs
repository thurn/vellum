// Generated from the card store by `just card header`: notes go below the end marker.
//! Alley Assailant {2}{B}
//! Creature — Vampire Rogue, 3/3
//!
//! This creature enters tapped.
//! Disguise {4}{B}{B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, target opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlleyAssailant
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 3),
                gain_life(you(), 3),
            ])),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{B}{B}")))])
    .card();
