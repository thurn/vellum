// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Fury {4}{W}{W}
//! Creature — Angel, 3/5
//!
//! Flying
//! When this creature dies, you may shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfFury
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &shuffle_into(
            Players::OwnerOf(that_card_from_your_graveyard()),
            that_card_from_your_graveyard(),
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
