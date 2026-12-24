// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgical Precision {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target creature with toughness 4 or greater. You gain 1 life.
//! • You draw a card and gain 2 life.
// End of the generated card header.
// Provisional (unread 57b68756fe37, rulings, ui): `just set debt` says what is left to settle.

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
