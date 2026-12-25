// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Subduer {2}{W}
//! Creature — Human Samurai, 3/2
//!
//! Whenever a Samurai or Warrior you control attacks alone, tap target creature you don't control.
// End of the generated card header.
// Provisional (unread 06b7f98a4659, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::ImperialSubduer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
