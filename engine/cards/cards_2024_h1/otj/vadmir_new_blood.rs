// Generated from the card store by `just card header`: notes go below the end marker.
//! Vadmir, New Blood {1}{B}
//! Legendary Creature — Vampire Rogue, 2/2
//!
//! Whenever you commit a crime, put a +1/+1 counter on Vadmir. This ability triggers only once each
//! turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
//! As long as Vadmir has four or more +1/+1 counters on it, it has menace and lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VadmirNewBlood
    .abilities(&[
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .triggers_once_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::MENACE.union(Keywords::LIFELINK),
            )],
        }),
    ])
    .card();
