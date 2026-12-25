// Generated from the card store by `just card header`: notes go below the end marker.
//! Obstinate Gargoyle {1}{W}{B}
//! Artifact Creature — Gargoyle, 2/2
//!
//! This creature has flying as long as it's modified. (Equipment, Auras you control, and counters
//! are modifications.)
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObstinateGargoyle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Modified)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::persist(),
    ])
    .card();
