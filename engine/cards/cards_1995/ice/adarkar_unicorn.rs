// Generated from the card store by `just card header`: notes go below the end marker.
//! Adarkar Unicorn {1}{W}{W}
//! Creature — Unicorn, 2/2
//!
//! {T}: Add {U} or {C}{U}. Spend this mana only to pay cumulative upkeep costs.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdarkarUnicorn
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &Term::or_with(ManaColor::Blue, ManaColor::Colorless),
    )
    .spent_only(&ManaRestriction::CUMULATIVE_UPKEEP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNICORN: &str = Card::AdarkarUnicorn;
    const REMORA: &str = Card::MysticRemora;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Unicorn pays {2} of a cumulative upkeep")
            .interaction(&[REMORA])
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(REMORA).counters(CounterKind::Age, 1),
                    Permanent::new(UNICORN),
                ],
            )
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(REMORA, 1),
                ME.tapped(UNICORN, 1),
            ]),
        // The land is all they can play: the creature's mana casts nothing.
        Scenario::new("The Unicorn's mana casts no spell")
            .interaction(&[Card::Opt])
            .battlefield(P0, &[UNICORN])
            .hand(P0, &[Card::Opt, Card::Island])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
