// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Eruption {4}{R}{R}
//! Sorcery
//!
//! Create a 4/4 red Dragon Elemental creature token with flying and prowess.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread af082a787e5b, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elemental Eruption
static DRAGON_ELEMENTAL: CardDef = Token::DragonElementalToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();

pub static CARD: CardDef = Printed::ElementalEruption
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &DRAGON_ELEMENTAL, 1)),
        Ability::storm(),
    ])
    .card()
    .creating(&[&DRAGON_ELEMENTAL]);
