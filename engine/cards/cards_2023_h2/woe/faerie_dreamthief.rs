// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Dreamthief {B}
//! Creature — Faerie Warlock, 1/1
//!
//! Flying
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! {2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieDreamthief
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
