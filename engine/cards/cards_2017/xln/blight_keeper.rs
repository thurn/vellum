// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Keeper {B}
//! Creature — Bat Imp, 1/1
//!
//! Flying
//! {7}{B}, {T}, Sacrifice this creature: Target opponent loses 4 life and you gain 4 life.
// End of the generated card header.
// Provisional (unread f9171933d5a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightKeeper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{B}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        lose_life(target_player(), 4),
        gain_life(you(), 4),
    ]))])
    .card();
