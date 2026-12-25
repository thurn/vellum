// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Thirst {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has lifelink and "Whenever a creature an opponent controls dies, put a +1/+1
//! counter on this creature." (Damage dealt by a creature with lifelink also causes its controller
//! to gain that much life.)
// End of the generated card header.
// Provisional (unread 9ef4f767d11d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::EternalThirst
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
