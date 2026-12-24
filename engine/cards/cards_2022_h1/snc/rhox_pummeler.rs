// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Pummeler {5}{G}
//! Creature — Rhino Soldier, 6/3
//!
//! This creature enters with a shield counter on it. (If it would be dealt damage or destroyed,
//! remove a shield counter from it instead.)
//! This creature has trample as long as it has a shield counter on it.
// End of the generated card header.
// Provisional (unread 3535d74ac54f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxPummeler
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                with_counter(CounterKind::Shield),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
