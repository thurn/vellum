// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Storm {1}{W}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Prevent all damage that would be dealt by instant and sorcery spells.
//! Creatures with flying don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_AND_SORCERY_SPELLS: DamageMatch = DamageMatch {
    source: Filter::All(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::InZone(Zone::Stack),
    ]),
    to: None,
    combat: None,
};

pub static CARD: CardDef = Printed::EnergyStorm
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::replacing(&Replacement::prevents_damage_matching(
            &INSTANT_AND_SORCERY_SPELLS,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
