// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor of the Pure {1}{W}
//! Enchantment
//!
//! White creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 1edfa49dec99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorOfThePure
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
