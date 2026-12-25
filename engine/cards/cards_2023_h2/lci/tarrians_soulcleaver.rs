// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarrian's Soulcleaver {1}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has vigilance.
//! Whenever another artifact or creature is put into a graveyard from the battlefield, put a +1/+1
//! counter on equipped creature.
//! Equip {2}
// End of the generated card header.
// Provisional (unread a7f76399ee65, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ])),
);

pub static CARD: CardDef = Printed::TarriansSoulcleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::PlusOne,
            1,
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
