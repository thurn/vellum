// Generated from the card store by `just card header`: notes go below the end marker.
//! Ash, Party Crasher {R}{W}
//! Legendary Creature — Human Peasant, 2/2
//!
//! Haste
//! Celebration — Whenever Ash attacks, if two or more nonland permanents entered the battlefield
//! under your control this turn, put a +1/+1 counter on Ash.
// End of the generated card header.
// Provisional (unread ac41c6d7c762, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshPartyCrasher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Raise the Alarm turns on Ash, Party Crasher's celebration")
                .interaction(&[Card::RaiseTheAlarm])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::AshPartyCrasher, Card::Plains, Card::Plains])
                .hand(P0, &[Card::RaiseTheAlarm])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::RaiseTheAlarm),
                    Action::choose(P0, DecisionKind::Attacker, Card::AshPartyCrasher),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ];
}
