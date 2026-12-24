// Generated from the card store by `just card header`: notes go below the end marker.
//! Grazing Kelpie {3}{G/U}
//! Creature — Beast, 2/3
//!
//! {G/U}, Sacrifice this creature: Put target card from a graveyard on the bottom of its owner's
//! library.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft a390c503e1f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrazingKelpie
    .abilities(&[
        Ability::activated(Cost::of(mana("{G/U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
        Ability::persist(),
    ])
    .card();
