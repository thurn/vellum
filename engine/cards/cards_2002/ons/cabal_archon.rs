// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Archon {2}{B}
//! Creature — Human Cleric, 2/2
//!
//! {B}, Sacrifice a Cleric: Target player loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread f300b3a0ba82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalArchon
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Cleric))],
    ))
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        lose_life(target_player(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
