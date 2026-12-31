// Generated from the card store by `just card header`: notes go below the end marker.
//! Bontu's Last Reckoning {1}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. Lands you control don't untap during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BontusLastReckoning
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
            you(),
            Types::LAND,
        ))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("bontu's last reckoning keeps its controller's lands tapped")
            .interaction(&["Adorned Pouncer", "Angel of Condemnation"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Swamp", "Adorned Pouncer"])
            .hand(P0, &["Bontu's Last Reckoning"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Angel of Condemnation", "Island"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Bontu's Last Reckoning"),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Swamp",
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Swamp",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Island",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Island",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Adorned Pouncer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Angel of Condemnation"),
                    count: 1,
                }),
            ]),
        Scenario::new("Bontu's Last Reckoning also holds a land that was played after it resolved")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(
                P0,
                &[Card::BontusLastReckoning, Card::Forest, Card::LlanowarElves],
            )
            .library(P0, &[Card::Swamp; 2])
            .library(P1, &[Card::Swamp; 2])
            .actions(&[
                ME.casts(Card::BontusLastReckoning),
                Resolve,
                ME.plays(Card::Forest),
                ME.casts(Card::LlanowarElves),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(Card::Forest, 1),
                ME.tapped(Card::Swamp, 3),
            ]),
    ];
}
