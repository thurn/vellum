// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte of Bahamut {1}{G}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "The first Dragon spell you cast each turn costs {2} less to
//! cast."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_DRAGON: RuleChange = RuleChange::nth_spell_costs(
    1,
    Players::You,
    Filter::Subtype(Subtype::Dragon),
    SpellCost::Less(2),
);

pub static CARD: CardDef = Printed::AcolyteOfBahamut
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::rule_change(&FIRST_DRAGON)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
