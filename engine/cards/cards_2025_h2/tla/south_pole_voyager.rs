// Generated from the card store by `just card header`: notes go below the end marker.
//! South Pole Voyager {1}{W}
//! Creature — Human Scout Ally, 2/2
//!
//! Whenever this creature or another Ally you control enters, you gain 1 life. If this is the
//! second time this ability has resolved this turn, draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SouthPoleVoyager
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
    ))
    .effect(&sequence(&[
        gain_life(you(), 1),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "South Pole Voyager draws a card when its trigger resolves a second time",
            )
            .interaction(&[Card::UniversalAutomaton])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::SouthPoleVoyager, Card::Wastes, Card::Wastes])
            .hand(P0, &[Card::UniversalAutomaton, Card::UniversalAutomaton])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::UniversalAutomaton),
                Action::cast(P0, Card::UniversalAutomaton),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        ];
}
