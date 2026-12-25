// Generated from the card store by `just card header`: notes go below the end marker.
//! Embercleave {4}{R}{R}
//! Legendary Artifact — Equipment
//!
//! Flash
//! This spell costs {1} less to cast for each attacking creature you control.
//! When Embercleave enters, attach it to target creature you control.
//! Equipped creature gets +1/+1 and has double strike and trample.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 4a0fea25cdf7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Embercleave
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])))),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
