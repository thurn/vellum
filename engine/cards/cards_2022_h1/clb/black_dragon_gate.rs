// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Dragon Gate
//! Land — Gate
//!
//! This land enters tapped.
//! As this land enters, choose a color other than black.
//! {T}: Add {B} or one mana of the chosen color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackDragonGate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_color_as_enters_other_than(
            ManaColor::Black,
        ))
        .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GATE: &str = Card::BlackDragonGate;
    const PATROL: &str = Card::WyrmsCrossingPatrol;
    const ANNEX: &str = Card::Annex;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Gate keeps its color under a new controller")
                .interaction(&[PATROL, ANNEX])
                .hand(P0, &[GATE])
                .hand(P1, &[ANNEX, PATROL])
                .battlefield(P1, &[Card::Island; 4])
                .library(P0, &[Card::Swamp; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.plays(GATE),
                    ME.chooses_color(Colors::WHITE),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(ANNEX),
                    THEM.targets(GATE),
                    Resolve,
                    advance_to(4, TurnStep::PrecombatMain),
                    // The Gate is the only source of white mana.
                    THEM.casts(PATROL),
                    Resolve,
                    THEM.controls(PATROL, 1),
                ]),
        ];
}
