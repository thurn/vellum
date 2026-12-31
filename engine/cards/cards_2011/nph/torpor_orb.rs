// Generated from the card store by `just card header`: notes go below the end marker.
//! Torpor Orb {2}
//! Artifact
//!
//! Creatures entering don't cause abilities to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SILENT_ENTRIES: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(Filter::Types(Types::CREATURE)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TorporOrb
    .abilities(&[Ability::rule_change(&SILENT_ENTRIES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Torpor Orb stops Wall of Omens from drawing")
            .interaction(&[Card::WallOfOmens])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::TorporOrb, Card::Plains, Card::Plains])
            .hand(P0, &[Card::WallOfOmens])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::WallOfOmens),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WallOfOmens,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::TorporOrb,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
            ]),
        Scenario::new("Torpor Orb does not stop Moonshadow from entering with its counters")
            .interaction(&[Card::Moonshadow, Card::MoggFanatic, Card::Wastes])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Swamp, Card::MoggFanatic, Card::Wastes, Card::Wastes],
            )
            .hand(P0, &[Card::TorporOrb, Card::Moonshadow])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Moonshadow),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::TorporOrb),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::activate(P0, Card::MoggFanatic, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::Moonshadow,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
            ]),
    ];
}
