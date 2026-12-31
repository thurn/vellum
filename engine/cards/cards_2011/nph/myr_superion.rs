// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Superion {2}
//! Artifact Creature — Myr, 5/6
//!
//! Spend only mana produced by creatures to cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrSuperion
    .abilities(&[Ability::spend_only_mana_from(Types::CREATURE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Myr Superion can be cast with mana produced by creatures")
                .interaction(&[Card::LlanowarElves])
                .battlefield(P0, &[Card::LlanowarElves, Card::LlanowarElves])
                .hand(P0, &[Card::MyrSuperion])
                .actions(&[
                    ME.casts(Card::MyrSuperion),
                    Resolve,
                    ME.controls(Card::MyrSuperion, 1),
                ]),
Scenario::new("testcostreductionwithmanasourcerestrictionworking")
.titled("Etherium Sculptor's reduction leaves Myr Superion payable with mana from creatures")
.interaction(&["Etherium Sculptor", "Llanowar Elves"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Etherium Sculptor", "Llanowar Elves"])
    .hand(P0, &["Myr Superion"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P0, "Myr Superion"),
        Action::pass(P0),
        Action::AdvanceTo { turn: 3, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: "Myr Superion", count: 1 }),
    ]),
];
}
