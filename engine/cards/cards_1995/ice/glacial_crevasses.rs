// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Crevasses {2}{R}
//! Enchantment
//!
//! Sacrifice a snow Mountain: Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialCrevasses
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Supertypes(Supertypes::SNOW),
        ]))]))
        .effect(&prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
