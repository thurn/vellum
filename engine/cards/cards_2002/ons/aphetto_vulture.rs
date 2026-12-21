// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Vulture {4}{B}{B}
//! Creature — Zombie Bird, 3/2
//!
//! Flying
//! When this creature dies, you may put target Zombie card from your graveyard on top of your
//! library.
// End of the generated card header.
// Phase draft 096b87ab95ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphettoVulture
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(
            you(),
            &put_into_library(target(), LibraryPosition::Top),
        ))])
    .card();
