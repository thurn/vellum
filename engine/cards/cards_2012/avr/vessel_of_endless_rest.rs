// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Endless Rest {3}
//! Artifact
//!
//! When this artifact enters, put target card from a graveyard on the bottom of its owner's
//! library.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread e6dc737657cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfEndlessRest
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
