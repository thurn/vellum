// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciplined Duelist {G}{W}{U}
//! Creature — Human Citizen, 2/1
//!
//! Double strike
//! This creature enters with a shield counter on it. (If it would be dealt damage or destroyed,
//! remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (unread a229579277c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisciplinedDuelist
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::Shield,
        &Amount::Fixed(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A shield counter saves Disciplined Duelist from Murder")
                .interaction(&[Card::Murder])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .permanents(
                    P0,
                    &[
                        Permanent::new(Card::DisciplinedDuelist).counters(CounterKind::Shield, 1),
                        Permanent::new(Card::Swamp),
                        Permanent::new(Card::Swamp),
                        Permanent::new(Card::Swamp),
                    ],
                )
                .hand(P0, &[Card::Murder])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Murder),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::DisciplinedDuelist,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::DisciplinedDuelist,
                        kind: CounterKind::Shield,
                        count: 0,
                    }),
                ]),
        ];
}
