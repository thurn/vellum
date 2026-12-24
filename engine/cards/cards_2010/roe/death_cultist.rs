// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Cultist {B}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice this creature: Target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 213fd95448b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathCultist
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
