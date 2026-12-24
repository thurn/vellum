// Generated from the card store by `just card header`: notes go below the end marker.
//! Reito Sentinel {3}
//! Artifact Creature — Construct, 3/3
//!
//! Defender
//! When this creature enters, target player mills three cards. (They put the top three cards of
//! their library into their graveyard.)
//! {3}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread bdb172920621, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReitoSentinel
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
