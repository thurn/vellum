// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentous Fall {2}{G}{G}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! You draw cards equal to the sacrificed creature's power, then you gain life equal to its
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);
pub static CARD: CardDef = Printed::MomentousFall
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Power(SACRIFICED),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(SACRIFICED),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("testsacrificecostandlki")
.titled("Momentous Fall uses the sacrificed creature's last power and toughness before undying returns it")
.interaction(&["Geralf's Messenger", "Glorious Anthem"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Forest", "Forest", "Forest", "Forest", "Geralf's Messenger", "Glorious Anthem"])
    .hand(P0, &["Momentous Fall"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, "Momentous Fall"),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: "Geralf's Messenger", count: 1 }),
        Action::assert(Assertion::Counters { player: P0, card: "Geralf's Messenger", kind: CounterKind::PlusOne, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: "Geralf's Messenger", token: false, power: 5, toughness: 4 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Hand, card: None, count: 4 }),
        Action::assert(Assertion::Life { player: P0, life: 23 }),
    ]),
Scenario::new("testsacrificecostforprogreen")
.titled("a creature with protection from green can be sacrificed to Momentous Fall")
.interaction(&["Mirran Crusader"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Forest", "Forest", "Forest", "Forest", "Mirran Crusader"])
    .hand(P0, &["Momentous Fall"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, "Momentous Fall"),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: "Mirran Crusader", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Hand, card: None, count: 2 }),
        Action::assert(Assertion::Life { player: P0, life: 22 }),
    ]),
];
}
