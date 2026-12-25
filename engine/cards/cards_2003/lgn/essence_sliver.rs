// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Sliver {3}{W}
//! Creature — Sliver, 3/3
//!
//! Whenever a Sliver deals damage, its controller gains that much life.
// End of the generated card header.
// Provisional (unread 78f128fcd6cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::EssenceSliver
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Any,
    ))
    .effect(&Effect::GainLife {
        player: controller_of(that_card()),
        amount: Amount::Carried,
    })])
    .card();
