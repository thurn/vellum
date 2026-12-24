// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearless Liberator {1}{R}
//! Creature — Dwarf Berserker, 2/1
//!
//! Boast — {2}{R}: Create a 2/1 red Dwarf Berserker creature token. (Activate only if this creature
//! attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 6baab9882307, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fearless Liberator
static DWARF_BERSERKER: CardDef = Token::DwarfBerserkerToken.card();

pub static CARD: CardDef = Printed::FearlessLiberator
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .boast()
        .effect(&create_tokens(you(), &DWARF_BERSERKER, 1))])
    .card()
    .creating(&[&DWARF_BERSERKER]);
