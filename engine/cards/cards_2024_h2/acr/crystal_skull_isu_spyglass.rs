// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Skull, Isu Spyglass {2}{U}{U}
//! Legendary Artifact
//!
//! You may look at the top card of your library any time.
//! You may play historic lands and cast historic spells from the top of your library. (Artifacts,
//! legendaries, and Sagas are historic.)
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalSkullIsuSpyglass
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: Zone::Library,
                lands: Filter::Historic,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Historic,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
