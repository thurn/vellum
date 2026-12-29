// Generated from the card store by `just card header`: notes go below the end marker.
//! Valko Indorian {3}{B}
//! Legendary Creature — Human Wizard, 2/4
//!
//! Rulebreaker — A deck with this commander can have Phyrexian cards of any color identity and any
//! basic land cards.
//! Phyrexian creatures you control have menace and lifelink.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValkoIndorian
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::SubtypeAndBasicLands(Subtype::Phyrexian),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::MENACE.union(Keywords::LIFELINK),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
