// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Thune {2}
//! Artifact — Equipment
//!
//! Equipped creature has vigilance. (Attacking doesn't cause it to tap.)
//! At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's white.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 15569b115a11, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfThune
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE)),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
