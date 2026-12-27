// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Clay {4}
//! Artifact Creature — Shapeshifter, */*
//!
//! As this creature enters, it becomes your choice of a 3/3 artifact creature, a 2/2 artifact
//! creature with flying, or a 1/6 Wall artifact creature with defender in addition to its other
//! types. (A creature with defender can't attack.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalClay
    .excepts(&[
        CopyException(&[CopyChange::PowerToughness(3, 3)]),
        CopyException(&[
            CopyChange::PowerToughness(2, 2),
            CopyChange::AddKeywords(Keywords::FLYING),
        ]),
        CopyException(&[
            CopyChange::PowerToughness(1, 6),
            CopyChange::AddSubtype(Subtype::Wall),
            CopyChange::AddKeywords(Keywords::DEFENDER),
        ]),
    ])
    .abilities(&[Ability::replacing(&Replacement::enters_as_form(&[
        ExceptIx::new(0),
        ExceptIx::new(1),
        ExceptIx::new(2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLAY: &str = Card::PrimalClay;

    const fn casting(name: &'static str) -> Scenario {
        Scenario::new(name).hand(P0, &[CLAY]).battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        casting("Primal Clay enters as a 1/6 Wall").actions(&[
            ME.casts(CLAY),
            Resolve,
            ME.chooses_form(2),
            ME.pt(CLAY, 1, 6),
            ME.has_subtype(CLAY, Subtype::Wall, true),
            ME.has_subtype(CLAY, Subtype::Shapeshifter, true),
        ]),
        casting("Primal Clay enters as a 2/2 that is no Wall").actions(&[
            ME.casts(CLAY),
            Resolve,
            ME.chooses_form(1),
            ME.pt(CLAY, 2, 2),
            ME.has_subtype(CLAY, Subtype::Wall, false),
        ]),
    ];
}
