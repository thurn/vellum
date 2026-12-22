// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Cadence {4}{U}
//! Creature — Human Wizard, 2/5
//!
//! {3}: Put target artifact, instant, or sorcery card from a graveyard on the bottom of its owner's
//! library.
// End of the generated card header.
// Phase draft d6643b4f5a20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfTheCadence
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
