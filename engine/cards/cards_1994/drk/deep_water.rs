// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Water {U}{U}
//! Enchantment
//!
//! {U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any
//! other type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLUE: ManaChange = ManaChange::ReplaceType {
    tapped: Filter::All(&[Filter::Types(Types::LAND), yours()]),
    to: ManaColor::Blue,
};

pub static CARD: CardDef = Printed::DeepWater
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .effect(&change_mana(&BLUE, Duration::EndOfTurn))])
    .card();
