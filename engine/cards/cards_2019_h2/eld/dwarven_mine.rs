// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Mine
//! Land — Mountain
//!
//! ({T}: Add {R}.)
//! This land enters tapped unless you control three or more other Mountains.
//! When this land enters untapped, create a 1/1 red Dwarf creature token.
// End of the generated card header.
// Provisional (unread 9df72acf24c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dwarven Mine
static DWARF: CardDef = Token::DwarfToken.card();

pub static CARD: CardDef = Printed::DwarvenMine
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            3,
            &Filter::Subtype(Subtype::Mountain),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).effect(&create_tokens(you(), &DWARF, 1)),
    ])
    .card()
    .creating(&[&DWARF]);
