// Generated from the card store by `just card header`: notes go below the end marker.
//! Meishin, the Mind Cage {4}{U}{U}{U}
//! Legendary Enchantment
//!
//! All creatures get -X/-0, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 7bd6b1e70c35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeishinTheMindCage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&hand_of(&Players::You)),
            &Amount::Fixed(0),
            PtSigns::Minus,
        )],
    })
    .where_x()])
    .card();
