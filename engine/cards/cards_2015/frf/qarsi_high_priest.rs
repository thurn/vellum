// Generated from the card store by `just card header`: notes go below the end marker.
//! Qarsi High Priest {B}
//! Creature — Human Cleric, 0/2
//!
//! {1}{B}, {T}, Sacrifice another creature: Manifest the top card of your library. (Put that card
//! onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if
//! it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QarsiHighPriest
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::TAP, CostPart::sacrifice_another(creature())],
    ))
    .effect(&Effect::manifest_top(&Players::You, 1))])
    .card();
