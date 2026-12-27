// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerie Worshippers {3}{U}
//! Creature — Human Cleric, 2/4
//!
//! Inspired — Whenever this creature becomes untapped, you may pay {2}{U}. If you do, create a 2/2
//! blue Bird enchantment creature token with flying.
// End of the generated card header.
// Provisional (unread de0c18d9b3b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aerie Worshippers
static BIRD: CardDef = Token::BirdTokenU22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AerieWorshippers
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{U}")),
            if_then(if_you_do(), &create_tokens(you(), &BIRD, 1)),
        ]))])
    .card()
    .creating(&[&BIRD]);
