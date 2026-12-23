// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Hypnotist {3}{B}{B}
//! Creature — Human Minion, 2/2
//!
//! Sacrifice a creature: Target player discards two cards. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 33ce580d1fda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticHypnotist
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .as_a_sorcery()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2)),
    ])
    .card();
