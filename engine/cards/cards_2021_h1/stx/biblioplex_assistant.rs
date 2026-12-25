// Generated from the card store by `just card header`: notes go below the end marker.
//! Biblioplex Assistant {4}
//! Artifact Creature — Gargoyle, 2/1
//!
//! Flying
//! When this creature enters, put up to one target instant or sorcery card from your graveyard on
//! top of your library.
// End of the generated card header.
// Provisional (unread 2a0b3ee49aa7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiblioplexAssistant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
