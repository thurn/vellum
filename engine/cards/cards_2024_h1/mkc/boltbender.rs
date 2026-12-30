// Generated from the card store by `just card header`: notes go below the end marker.
//! Boltbender {3}{R}
//! Creature — Goblin Wizard, 4/2
//!
//! Disguise {1}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, you may choose new targets for any number of other spells
//! and/or abilities.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boltbender
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .effect(&Effect::OnStack(StackEffect::RetargetAnyOthers))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{R}")))])
    .card();
