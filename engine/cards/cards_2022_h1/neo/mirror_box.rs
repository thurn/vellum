// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Box {3}
//! Artifact
//!
//! The "legend rule" doesn't apply to permanents you control.
//! Each legendary creature you control gets +1/+1.
//! Each nontoken creature you control gets +1/+1 for each other creature you control with the same
//! name as that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]));

const NONTOKEN_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Token),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

/// "Each other creature you control with the same name as that creature": counted for each creature
/// that the ability affects, which [`Objects::Those`] names.
static ITS_NAMESAKES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SameNameAs(&Objects::Those),
]))));

pub static CARD: CardDef = Printed::MirrorBox
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(permanents(Filter::Whose(&Players::You))),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: LEGENDARY_CREATURES_YOU_CONTROL,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: NONTOKEN_CREATURES_YOU_CONTROL,
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_NAMESAKES, &ITS_NAMESAKES)],
        }),
    ])
    .card();
