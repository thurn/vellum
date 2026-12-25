// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorating Hot Spring {1}{R}{G}
//! Enchantment
//!
//! This enchantment enters with four +1/+1 counters on it.
//! Modified creatures you control have haste. (Equipment, Auras you control, and counters are
//! modifications.)
//! Remove a +1/+1 counter from this enchantment: Put a +1/+1 counter on target creature you
//! control. Activate only as a sorcery and only once each turn.
// End of the generated card header.
// Provisional (unread c43225d71b42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvigoratingHotSpring
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .once_each_turn()
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
