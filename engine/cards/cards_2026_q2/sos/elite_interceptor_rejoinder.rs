// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Interceptor {W}
//! Creature — Human Wizard, 1/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Rejoinder {1}{W}
//! Sorcery
//!
//! You may tap or untap target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EliteInterceptorRejoinder,
    PrintedShape::EliteInterceptor,
    &[
        Printed::EliteInterceptor.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::Rejoinder.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                may(
                    you(),
                    &if_else(
                        Condition::Is(target(), Filter::Tapped),
                        &Effect::Untap(target()),
                        &Effect::Tap(target()),
                    ),
                ),
                draw(you(), 1),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::EliteInterceptorRejoinder;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Rejoinder can leave its target alone and still draws")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Plains; 3])
        .library(P0, &[Card::Island])
        .actions(&[
            ME.casts("Elite Interceptor"),
            Resolve,
            ME.casts_face("Rejoinder", FaceIx::BACK),
            Resolve,
            ME.no(),
            ME.tapped("Elite Interceptor", 0),
            ME.has(Zone::Hand, Card::Island, 1),
        ])];
}
