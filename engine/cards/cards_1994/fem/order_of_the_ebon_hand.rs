// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the Ebon Hand {B}{B}
//! Creature — Cleric Knight, 2/1
//!
//! Protection from white
//! {B}: This creature gains first strike until end of turn.
//! {B}{B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 2dc32bd15d63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfTheEbonHand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
