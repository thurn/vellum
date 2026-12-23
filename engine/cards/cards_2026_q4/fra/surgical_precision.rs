// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgical Precision {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target creature with toughness 4 or greater. You gain 1 life.
//! • You draw a card and gain 2 life.
// End of the generated card header.
// Phase draft 57b68756fe37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgicalPrecision
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[destroy(target()), gain_life(you(), 1)]),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
            )],
        ),
        Mode::new(&sequence(&[draw(you(), 1), gain_life(you(), 2)]), &[]),
    ]))])
    .card();
