// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Valkas {2}
//! Artifact — Equipment
//!
//! Equipped creature has haste. (It can attack and {T} no matter when it came under your control.)
//! At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's red.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 3c8781af0f8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfValkas
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::RED)),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
