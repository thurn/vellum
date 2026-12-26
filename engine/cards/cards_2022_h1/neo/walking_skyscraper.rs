// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Skyscraper {8}
//! Artifact Creature — Construct, 8/8
//!
//! This spell costs {1} less to cast for each modified creature you control. (Equipment, Auras you
//! control, and counters are modifications.)
//! Trample
//! This creature has hexproof as long as it's untapped. (It can't be the target of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 4221d5e3ef27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingSkyscraper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])))),
        ))
        .on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
