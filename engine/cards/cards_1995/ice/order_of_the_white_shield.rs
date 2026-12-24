// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the White Shield {W}{W}
//! Creature — Human Knight, 2/1
//!
//! Protection from black
//! {W}: This creature gains first strike until end of turn.
//! {W}{W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 714a07329d54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfTheWhiteShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
