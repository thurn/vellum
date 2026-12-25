// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilization {2}{W}
//! Enchantment
//!
//! Soldier creatures have vigilance.
//! {2}{W}: Create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (unread efc3c7c3d9ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mobilization
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::Mobilization
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Soldier),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
