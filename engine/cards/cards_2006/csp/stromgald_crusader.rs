// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromgald Crusader {B}{B}
//! Creature — Zombie Knight, 2/1
//!
//! Protection from white
//! {B}: This creature gains flying until end of turn.
//! {B}{B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c90f5d37153a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromgaldCrusader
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
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
