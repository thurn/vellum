// Generated from the card store by `just card header`: notes go below the end marker.
//! Criminal Past {2}{B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have menace and "This creature gets +X/+0, where X is the number of
//! creature cards in your graveyard." (A creature with menace can't be blocked except by two or
//! more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CriminalPast
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::MENACE),
            Modification::grant(0),
        ],
    })
    .where_x()])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
