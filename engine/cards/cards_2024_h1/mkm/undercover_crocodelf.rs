// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercover Crocodelf {4}{G}{U}
//! Creature — Elf Crocodile Detective, 5/5
//!
//! Whenever this creature deals combat damage to a player, investigate. (Create a Clue token. It's
//! an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Disguise {3}{G/U}{G/U} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::UndercoverCrocodelf
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&investigate()),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{3}{G/U}{G/U}")))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
