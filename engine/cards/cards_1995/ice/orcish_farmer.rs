// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Farmer {1}{R}{R}
//! Creature — Orc, 2/2
//!
//! {T}: Target land becomes a Swamp until its controller's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishFarmer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(land()))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
            Duration::UntilTheirNextUntapStep(&Players::ControllerOf(target())),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FARMER: &str = Card::OrcishFarmer;
    const FOREST: &str = Card::Forest;

    const FARMING: Scenario = Scenario::setup()
        .battlefield(P0, &[FARMER, Card::Island])
        .battlefield(P1, &[FOREST])
        .library(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
        .library(P1, &[Card::Mountain, Card::Mountain, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[
        FARMING
            .titled("an opponent's land is a Swamp until their next untap step")
            .actions(&[
                ME.activates(FARMER, 0),
                ME.targets(FOREST),
                Resolve,
                THEM.has_subtype(FOREST, Subtype::Swamp, true),
                THEM.has_subtype(FOREST, Subtype::Forest, false),
                advance_to(1, TurnStep::End),
                THEM.has_subtype(FOREST, Subtype::Swamp, true),
                advance_to(2, TurnStep::Upkeep),
                THEM.has_subtype(FOREST, Subtype::Swamp, false),
                THEM.has_subtype(FOREST, Subtype::Forest, true),
            ]),
        FARMING
            .titled("your own land is a Swamp through the opponent's turn")
            .actions(&[
                ME.activates(FARMER, 0),
                ME.targets(Card::Island),
                Resolve,
                advance_to(2, TurnStep::End),
                ME.has_subtype(Card::Island, Subtype::Swamp, true),
                advance_to(3, TurnStep::Upkeep),
                ME.has_subtype(Card::Island, Subtype::Swamp, false),
                ME.has_subtype(Card::Island, Subtype::Island, true),
            ]),
        Scenario::new("the Swamp type lasts until its controller's next untap step")
            .interaction(&["Reliquary Tower"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Orcish Farmer", "Orcish Farmer", "Plains"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Reliquary Tower"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::activate(P0, "Orcish Farmer", 0),
                Action::choose(P0, DecisionKind::Target, "Plains"),
                Action::activate(P0, "Orcish Farmer", 0),
                Action::choose(P0, DecisionKind::Target, "Reliquary Tower"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Swamp,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Plains,
                    has: false,
                }),
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: "Reliquary Tower",
                    subtype: Subtype::Swamp,
                    has: true,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: "Reliquary Tower",
                    subtype: Subtype::Swamp,
                    has: false,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Swamp,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Plains,
                    has: false,
                }),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Swamp,
                    has: false,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Plains,
                    has: true,
                }),
            ]),
    ];
}
