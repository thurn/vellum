// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrathful Raptors {4}{R}
//! Creature — Dinosaur, 5/5
//!
//! Trample
//! Whenever a Dinosaur you control is dealt damage, it deals that much damage to any target that
//! isn't a Dinosaur.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject, TargetKind};

const DINOSAUR: Filter = Filter::Subtype(Subtype::Dinosaur);

/// Any target that isn't a Dinosaur. The filter is read for permanents, so a player is one too.
static NOT_A_DINOSAUR: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::All(&[
        Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        ),
        Filter::Not(&DINOSAUR),
    ]),
);

pub static CARD: CardDef = Printed::WrathfulRaptors
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        Subject::A(Filter::All(&[DINOSAUR, yours()])),
        false,
    ))
    .target(&NOT_A_DINOSAUR)
    .effect(&damage_from(
        Objects::TriggeredOn,
        &Recipients::target(SpecIx::new(0)),
        Amount::Carried,
    ))])
    .card();
