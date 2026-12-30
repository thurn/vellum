// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Embrace {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying.
//! Whenever a creature dealt damage by enchanted creature this turn dies, put a +1/+1 counter on
//! that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DEALT_DAMAGE_BY_HOST,
    ])),
);

pub static CARD: CardDef = Printed::VampiricEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::triggered(&DAMAGED_DIES).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
