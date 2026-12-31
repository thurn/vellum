// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodflow Connoisseur {2}{B}
//! Creature — Vampire, 1/1
//!
//! Sacrifice a creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread eb4b7801824c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodflowConnoisseur
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Mesmeric Fiend killed by Lightning Bolt returns the exiled Bloodflow Connoisseur",
    )
    .interaction(&[Card::LightningBolt, Card::MesmericFiend])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &["Swamp", "Swamp"])
    .hand(P0, &["Mesmeric Fiend", "Mesmeric Fiend"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Mountain", "Mountain"])
    .hand(P1, &["Bloodflow Connoisseur", "Lightning Bolt"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Mesmeric Fiend"),
        Action::pass(P1),
        Action::pass(P1),
        Action::choose(P0, DecisionKind::ChooseObject, "Bloodflow Connoisseur"),
        Action::pass(P1),
        Action::cast(P1, "Lightning Bolt"),
        Action::choose(P1, DecisionKind::Target, "Mesmeric Fiend"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::DeclareAttackers,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Mesmeric Fiend"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Lightning Bolt"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some("Bloodflow Connoisseur"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some("Bloodflow Connoisseur"),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some("Bloodflow Connoisseur"),
            count: 0,
        }),
    ])];
}
