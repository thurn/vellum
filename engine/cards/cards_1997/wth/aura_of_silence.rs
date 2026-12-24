// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura of Silence {1}{W}{W}
//! Enchantment
//!
//! Artifact and enchantment spells your opponents cast cost {2} more to cast.
//! Sacrifice this enchantment: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 826f2ad970bf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraOfSilence
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            SpellCost::More(2),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
