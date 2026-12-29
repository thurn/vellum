// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex Devastator {8}{G}{G}
//! Creature — Chimera Hydra, 10/10
//!
//! Cascade, cascade, cascade, cascade (When you cast this spell, exile cards from the top of your
//! library until you exile a nonland card that costs less. You may cast it without paying its mana
//! cost. Put the exiled cards on the bottom in a random order. Multiple instances of cascade each
//! trigger separately.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApexDevastator
    .abilities(&[
        Ability::cascade(),
        Ability::cascade(),
        Ability::cascade(),
        Ability::cascade(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const APEX: &str = Card::ApexDevastator;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Apex Devastator cascades four times, each spell resolving before the next cascade",
    )
    .hand(P0, &[APEX])
    .battlefield(
        P0,
        &[
            FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
        ],
    )
    .library(P0, &[FOREST, BEARS, FOREST, BEARS, BEARS, BEARS])
    .actions(&[
        ME.casts(APEX),
        ME.chooses(DecisionKind::TriggerOrder, APEX),
        ME.chooses(DecisionKind::TriggerOrder, APEX),
        ME.chooses(DecisionKind::TriggerOrder, APEX),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, BEARS),
        Resolve,
        Resolve,
        ME.chooses(DecisionKind::CastOffer, BEARS),
        Resolve,
        Resolve,
        ME.chooses(DecisionKind::CastOffer, BEARS),
        Resolve,
        Resolve,
        ME.chooses(DecisionKind::CastOffer, BEARS),
        Resolve,
        Resolve,
        ME.controls(BEARS, 4),
        ME.controls(APEX, 1),
        ME.has_cards(Zone::Library, 2),
    ])];
}
