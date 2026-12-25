// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Nyx-Smith {2}{R}
//! Creature — Satyr Shaman, 2/1
//!
//! Haste
//! Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do, create a 3/1
//! red Elemental enchantment creature token with haste.
// End of the generated card header.
// Provisional (unread dcc092a11ebf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Satyr Nyx-Smith
static ELEMENTAL: CardDef = Token::ElementalTokenR.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::SatyrNyxSmith
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{R}")),
            if_then(if_you_do(), &create_tokens(you(), &ELEMENTAL, 1)),
        ]))])
    .card()
    .creating(&[&ELEMENTAL]);
