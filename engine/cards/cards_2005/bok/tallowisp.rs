// Generated from the card store by `just card header`: notes go below the end marker.
//! Tallowisp {1}{W}
//! Creature — Spirit, 1/3
//!
//! Whenever you cast a Spirit or Arcane spell, you may search your library for an Aura card with
//! enchant creature, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tallowisp
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::EnchantsCreature]),
            Found::RevealToHand,
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
