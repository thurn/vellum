// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Stronghold
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}{B}, {T}: Put target creature card from your graveyard on top of your library.
// End of the generated card header.
// Phase draft ff0546c479ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolrathsStronghold
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
