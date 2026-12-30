// Generated from the card store by `just card header`: notes go below the end marker.
//! Overburden {1}{U}
//! Enchantment
//!
//! Whenever a player puts a nontoken creature onto the battlefield, that player returns a land they
//! control to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overburden
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                ])),
            )
        },
    )
    .effect(&sequence(&[
        choose(
            controller_of(Objects::TriggeredOn),
            permanents_controlled_by(
                &Players::ControllerOf(Objects::TriggeredOn),
                Filter::Types(Types::LAND),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BURDEN: &str = Card::Overburden;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Overburden still returns a land when the creature has left before its trigger resolves",
    )
    .interaction(&[Card::Unsummon])
    .battlefield(P1, &[BURDEN])
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Plains,
        ],
    )
    .hand(P0, &[Prop::Vanilla, Card::Unsummon])
    .actions(&[
        ME.casts(Prop::Vanilla),
        Resolve,
        ME.casts(Card::Unsummon),
        Resolve,
        Resolve,
        ME.chooses(DecisionKind::ChooseObject, Card::Plains),
        ME.has(Zone::Hand, Card::Plains, 1),
    ])];
}
