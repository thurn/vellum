// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Plot {3}{B}
//! Instant
//!
//! Choose one —
//! • Destroy target creature or planeswalker.
//! • Return target Zombie creature card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyPlot
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            ))],
        ),
        Mode::new(
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Zombie),
                yours(),
            ]))],
        ),
    ]))])
    .card();
