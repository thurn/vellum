// Generated from the card store by `just card header`: notes go below the end marker.
//! Hushwing Gryff {2}{W}
//! Creature — Hippogriff, 2/1
//!
//! Flash
//! Flying
//! Creatures entering don't cause abilities to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HushwingGryff
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::EnteringCausesNoTriggers(creature()),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hushwing Gryff stops a creature's enters trigger")
                .interaction(&[Card::TreacherousPitDweller, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::HushwingGryff, Card::TreacherousPitDweller])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Attacker, Card::TreacherousPitDweller),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::TreacherousPitDweller),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::TreacherousPitDweller,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::TreacherousPitDweller,
                        token: false,
                        power: 5,
                        toughness: 4,
                    }),
                ]),
        ];
}
