// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoverstone Pilgrim {5}
//! Artifact Creature — Golem, 2/5
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! {2}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 61f743b4fe20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoverstonePilgrim
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
