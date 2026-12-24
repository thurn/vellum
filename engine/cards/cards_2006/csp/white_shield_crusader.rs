// Generated from the card store by `just card header`: notes go below the end marker.
//! White Shield Crusader {W}{W}
//! Creature — Human Knight, 2/1
//!
//! Protection from black
//! {W}: This creature gains flying until end of turn.
//! {W}{W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9bada645f9b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteShieldCrusader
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
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
