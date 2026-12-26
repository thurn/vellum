// Generated from the card store by `just card header`: notes go below the end marker.
//! Makindi Ox {4}{W}
//! Creature — Ox, 4/4
//!
//! Landfall — Whenever a land you control enters, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MakindiOx
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OX: &str = Card::MakindiOx;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Makindi Ox taps the opposing creature its controller chooses")
            .hand(P0, &[Card::Plains])
            .battlefield(P0, &[OX])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                // The Ox itself is not a legal target.
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("Makindi Ox and Akoum Hellhound order their landfall triggers")
            .interaction(&[Card::AkoumHellhound])
            .hand(P0, &[Card::Plains])
            .battlefield(P0, &[OX, Card::AkoumHellhound])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                ME.chooses(DecisionKind::TriggerOrder, OX),
                ME.targets(Prop::Flier),
                stack(2),
                Resolve,
                Resolve,
                ME.pt(Card::AkoumHellhound, 2, 3),
                THEM.tapped(Prop::Flier, 1),
            ]),
    ];
}
