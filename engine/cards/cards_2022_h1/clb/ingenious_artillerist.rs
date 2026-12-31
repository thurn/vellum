// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Artillerist {2}{R}
//! Creature — Human Artificer, 3/1
//!
//! Whenever one or more artifacts you control enter, this creature deals that much damage to each
//! opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::IngeniousArtillerist
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        )
        .batched(),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(Players::EachOpponent),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Ingenious Artillerist counts only the artifacts entering under its controller's control",
    )
    .interaction(&[Card::KiboUktabiPrince])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::IngeniousArtillerist, Card::KiboUktabiPrince])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::activate(P0, Card::KiboUktabiPrince, 0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Banana",
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: "Banana",
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 19,
        }),
    ])];
}
