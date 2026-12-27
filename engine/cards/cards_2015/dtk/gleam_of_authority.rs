// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleam of Authority {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each +1/+1 counter on other creatures you control.
//! Enchanted creature has vigilance and "{W}, {T}: Bolster 1." (To bolster 1, choose a creature
//! with the least toughness among creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The +1/+1 counters on creatures you control other than the enchanted one.
static COUNTERS_ON_OTHERS: Amount = Amount::Counters(
    Objects::ExceptThose(&permanents(creature_you_control())),
    CounterKind::PlusOne,
);

pub static CARD: CardDef = Printed::GleamOfAuthority
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &COUNTERS_ON_OTHERS,
                &COUNTERS_ON_OTHERS,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&bolster(1))])
    .card();
