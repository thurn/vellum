// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Stromgald {B}{B}
//! Creature — Human Knight, 2/1
//!
//! Protection from white
//! {B}: This creature gains first strike until end of turn.
//! {B}{B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 0b8b6c6dad86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfStromgald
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
