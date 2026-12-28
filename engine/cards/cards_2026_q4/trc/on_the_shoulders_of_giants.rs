// Generated from the card store by `just card header`: notes go below the end marker.
//! On the Shoulders of Giants {2}{U}
//! Enchantment
//!
//! Historic creatures you control have flying. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnTheShouldersOfGiants
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Historic,
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
