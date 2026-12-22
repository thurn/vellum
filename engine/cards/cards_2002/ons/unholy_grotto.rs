// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Grotto
//! Land
//!
//! {T}: Add {C}.
//! {B}, {T}: Put target Zombie card from your graveyard on top of your library.
// End of the generated card header.
// Phase draft a19fac852bf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyGrotto
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
