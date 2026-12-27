// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Hatchling {2}{R}{G}
//! Creature — Dragon, 2/2
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! This creature has flying and trample if it devoured a creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteHatchling
    .abilities(&[
        Ability::devour(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devoured(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::TRAMPLE),
            )],
        }),
    ])
    .card();
