// Generated from the card store by `just card header`: notes go below the end marker.
//! Stillmoon Cavalier {1}{W/B}{W/B}
//! Creature — Zombie Knight, 2/1
//!
//! Protection from white and from black
//! {W/B}: This creature gains flying until end of turn.
//! {W/B}: This creature gains first strike until end of turn.
//! {W/B}{W/B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e3e6684c631a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StillmoonCavalier
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE.union(Colors::BLACK),
            ))],
        }),
        Ability::activated(Cost::mana(mana("{W/B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W/B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W/B}{W/B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
