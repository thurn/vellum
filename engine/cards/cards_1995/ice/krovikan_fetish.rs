// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Fetish {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card at the beginning of the next turn's upkeep.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (unread 5954d62afcb3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanFetish
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&delay(3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
