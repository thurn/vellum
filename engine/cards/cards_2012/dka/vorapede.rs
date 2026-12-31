// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorapede {2}{G}{G}{G}
//! Creature — Insect, 5/4
//!
//! Vigilance, trample
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vorapede
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::undying()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vorapede taken by Act of Treason and destroyed returns to its owner")
                .interaction(&[Card::ActOfTreason, Card::DoomBlade])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::ActOfTreason])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Vorapede, Card::Swamp, Card::Swamp])
                .hand(P1, &[Card::DoomBlade])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::ActOfTreason),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::Attacker, Card::Vorapede),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::DoomBlade),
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
                        life: 15,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::ActOfTreason),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::DoomBlade),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Vorapede,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Vorapede,
                        count: 0,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P1,
                        card: Card::Vorapede,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::Vorapede,
                        token: false,
                        power: 6,
                        toughness: 5,
                    }),
                ]),
        ];
}
