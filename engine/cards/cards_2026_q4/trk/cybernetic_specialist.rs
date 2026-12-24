// Generated from the card store by `just card header`: notes go below the end marker.
//! Cybernetic Specialist {2}
//! Artifact Creature — Human Scientist, 2/1
//!
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
//! {1}, {T}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (unread 24f721a328c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyberneticSpecialist
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
