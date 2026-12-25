// Generated from the card store by `just card header`: notes go below the end marker.
//! Backlash {1}{B}{R}
//! Instant
//!
//! Tap target untapped creature. That creature deals damage equal to its power to its controller.
// End of the generated card header.
// Provisional (unread f98f71d31fc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Backlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            damage_from(
                nth_target(0),
                &Recipients::Players(controller_of(target())),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
