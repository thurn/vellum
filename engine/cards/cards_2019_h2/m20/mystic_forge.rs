// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Forge {4}
//! Artifact
//!
//! You may look at the top card of your library any time.
//! You may cast artifact spells and colorless spells from the top of your library.
//! {T}, Pay 1 life: Exile the top card of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticForge
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Colorless]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .effect(&exile(top_of_library(&you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
