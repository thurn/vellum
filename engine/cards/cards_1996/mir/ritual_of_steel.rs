// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Steel {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card at the beginning of the next turn's upkeep.
//! Enchanted creature gets +0/+2.
// End of the generated card header.
// Provisional (unread 06845526fd1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfSteel
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&delay(3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
