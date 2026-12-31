// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Infusion {12}{U}{U}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Untap all artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkmothInfusion
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&Effect::Untap(permanents(Filter::Types(Types::ARTIFACT)))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Affinity for artifacts lets twelve Banners pay the generic cost of Blinkmoth Infusion",
    )
    .interaction(&[Card::AbzanBanner])
    .at(1, P0, TurnStep::PrecombatMain)
    .format(GameFormat::Commander)
    .battlefield(
        P0,
        &[
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::AbzanBanner,
            Card::Island,
            Card::Island,
        ],
    )
    .hand(P0, &[Card::BlinkmothInfusion])
    .command_zone(P0, &[Prop::Vanilla])
    .command_zone(P1, &[Prop::Vanilla])
    .actions(&[
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some(Card::BlinkmothInfusion),
            count: 1,
        }),
        Action::cast(P0, Card::BlinkmothInfusion),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some(Card::BlinkmothInfusion),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::BlinkmothInfusion),
            count: 1,
        }),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
    ])];
}
