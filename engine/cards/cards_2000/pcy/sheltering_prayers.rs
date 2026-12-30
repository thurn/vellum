// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltering Prayers {W}
//! Enchantment
//!
//! Basic lands each player controls have shroud as long as that player controls three or fewer
//! lands. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteringPrayers
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
            Filter::ControllerHasAtMost(3, &Filter::Types(Types::LAND)),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
