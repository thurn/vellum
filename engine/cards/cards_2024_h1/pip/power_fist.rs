// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Fist {1}{G}
//! Artifact — Equipment
//!
//! Equipped creature has trample and "Whenever this creature deals combat damage to a player, put
//! that many +1/+1 counters on it."
//! Equip {2}
// End of the generated card header.
// Provisional (unread c97d292cce45, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerFist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .card();
