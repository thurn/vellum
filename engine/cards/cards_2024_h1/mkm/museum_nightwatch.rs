// Generated from the card store by `just card header`: notes go below the end marker.
//! Museum Nightwatch {3}{W}
//! Creature — Centaur Soldier, 3/2
//!
//! When this creature dies, create a 2/2 white and blue Detective creature token.
//! Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MuseumNightwatch
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &crate::tokens::DETECTIVE,
        1,
    ))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{W}")))])
    .card()
    .creating(&[&crate::tokens::DETECTIVE]);
