// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethersphere Harvester {3}
//! Artifact — Vehicle, 3/5
//!
//! Flying
//! When this Vehicle enters, you get {E}{E} (two energy counters).
//! Pay {E}: This Vehicle gains lifelink until end of turn.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread d98a99bb5403, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethersphereHarvester
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
        Ability::crew(1),
    ])
    .card();
