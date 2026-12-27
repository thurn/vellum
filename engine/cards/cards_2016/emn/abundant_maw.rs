// Generated from the card store by `just card header`: notes go below the end marker.
//! Abundant Maw {8}
//! Creature — Eldrazi Leech, 6/4
//!
//! Emerge {6}{B} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, target opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbundantMaw
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::emerge(
        mana("{6}{B}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
