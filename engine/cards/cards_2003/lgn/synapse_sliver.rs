// Generated from the card store by `just card header`: notes go below the end marker.
//! Synapse Sliver {4}{U}
//! Creature — Sliver, 3/3
//!
//! Whenever a Sliver deals combat damage to a player, its controller may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SynapseSliver
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&may(
        controller_of(that_card()),
        &draw(controller_of(that_card()), 1),
    ))])
    .card();
