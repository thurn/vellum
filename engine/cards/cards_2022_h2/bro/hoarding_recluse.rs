// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarding Recluse {3}{G}
//! Creature — Spider, 2/3
//!
//! Reach, deathtouch
//! When this creature dies, put up to one other target card from a graveyard on the bottom of its
//! owner's library.
// End of the generated card header.
// Provisional (unread 6a5b127b4686, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoardingRecluse
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Any).other())
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
