// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Fury {4}{W}{W}
//! Creature — Angel, 3/5
//!
//! Flying
//! When this creature dies, you may shuffle it into its owner's library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfFury
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &shuffle_into(owner_of(Objects::This), Objects::This),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
