// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Lavarunner {R}
//! Creature — Human Wizard, 1/2
//!
//! As long as there are two or more instant and/or sorcery cards in your graveyard, this creature
//! gets +1/+0 and has haste. (It can attack and {T} as soon as it comes under your control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituLavarunner
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
