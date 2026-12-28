// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravegouger {2}{B}
//! Creature — Nightmare Horror, 2/2
//!
//! When this creature enters, exile up to two target cards from a single graveyard.
//! When this creature leaves the battlefield, return the exiled cards to their owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravegouger
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&put_into_graveyard(exiled_with_this())),
    ])
    .card();
