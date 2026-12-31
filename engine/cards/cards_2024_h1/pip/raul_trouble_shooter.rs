// Generated from the card store by `just card header`: notes go below the end marker.
//! Raul, Trouble Shooter {1}{U}{B}
//! Legendary Creature — Zombie Mutant Rogue, 1/4
//!
//! Once during each of your turns, you may cast a spell from among cards in your graveyard that
//! were milled this turn.
//! {T}: Each player mills a card. (They each put the top card of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Cards in your graveyard that were milled this turn."
static MILLED: EachTurnAmong = EachTurnAmong {
    spells: Filter::Any,
    cards: Filter::GraveArrival(GraveArrival::Milled),
};

pub static CARD: CardDef = Printed::RaulTroubleShooter
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_among(&MILLED),
        Ability::activated(Cost::TAP).effect(&mill(each_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Raul casts the Ice half of a milled Fire // Ice")
            .interaction(&[Card::FireIce, Card::Memnite])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::RaulTroubleShooter, Card::Island, Card::Island])
            .library(
                P0,
                &[
                    Card::FireIce,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::Memnite])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::RaulTroubleShooter, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::Cast {
                    player: P0,
                    card: Card::FireIce,
                    face: FaceIx::BACK,
                    costs: Castings::NONE,
                },
                Action::choose(P0, DecisionKind::Target, Card::Memnite),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Fire // Ice"),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Island,
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Island,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Memnite,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Memnite,
                    count: 1,
                }),
            ]),
        Scenario::new("Raul casts cards milled before Raul entered")
            .interaction(&[
                Card::UndergroundSea,
                Card::ThoughtScour,
                Card::Memnite,
                Card::BumpInTheNight,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                ],
            )
            .hand(P0, &[Card::RaulTroubleShooter, Card::ThoughtScour])
            .library(
                P0,
                &[
                    Card::Memnite,
                    Card::BumpInTheNight,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ThoughtScour),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::RaulTroubleShooter),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::BumpInTheNight,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::Memnite,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::ThoughtScour,
                    available: false,
                }),
                Action::cast(P0, Card::BumpInTheNight),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::BumpInTheNight,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::Memnite,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::ThoughtScour,
                    available: false,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 3,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
        Scenario::new("a Lightning Bolt cast with Raul is not offered again")
            .interaction(&[Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::RaulTroubleShooter, Card::Mountain, Card::Mountain],
            )
            .library(
                P0,
                &[
                    Card::LightningBolt,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::RaulTroubleShooter, 1),
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::LightningBolt,
                    available: true,
                }),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Card::LightningBolt,
                    available: false,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Mountain,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Mountain,
                    count: 0,
                }),
            ]),
    ];
}
