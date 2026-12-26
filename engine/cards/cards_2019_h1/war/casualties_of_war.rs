// Generated from the card store by `just card header`: notes go below the end marker.
//! Casualties of War {2}{B}{B}{G}{G}
//! Sorcery
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target creature.
//! • Destroy target enchantment.
//! • Destroy target land.
//! • Destroy target planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CasualtiesOfWar
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 5),
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
            ),
            Mode::new(&destroy(target()), &[TargetSpec::permanent(creature())]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
            ),
            Mode::new(&destroy(target()), &[TargetSpec::permanent(land())]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))],
            ),
        ],
    ))])
    .card();
