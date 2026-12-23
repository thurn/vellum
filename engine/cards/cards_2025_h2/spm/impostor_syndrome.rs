// Generated from the card store by `just card header`: notes go below the end marker.
//! Impostor Syndrome {4}{U}{U}
//! Enchantment
//!
//! Whenever a nontoken creature you control deals combat damage to a player, create a token that's
//! a copy of it, except it isn't legendary.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ImpostorSyndrome
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[creature(), nontoken(), yours()])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_copy_except(
        you(),
        Objects::TriggeredOn,
        ExceptIx::new(0),
    ))])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
