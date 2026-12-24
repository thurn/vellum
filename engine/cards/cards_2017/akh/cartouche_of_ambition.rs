// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Ambition {2}{B}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, you may put a -1/-1 counter on target creature.
//! Enchanted creature gets +1/+1 and has lifelink.
// End of the generated card header.
// Provisional (unread 387c59370ddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartoucheOfAmbition
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &add_counters(target(), CounterKind::MinusOne, 1),
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
    ])
    .card();
