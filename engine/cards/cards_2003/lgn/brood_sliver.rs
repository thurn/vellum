// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Sliver {4}{G}
//! Creature — Sliver, 3/3
//!
//! Whenever a Sliver deals combat damage to a player, its controller may create a 1/1 colorless
//! Sliver creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef = Printed::BroodSliver
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&may(
        controller_of(that_card()),
        &create_tokens(controller_of(that_card()), &SLIVER, 1),
    ))])
    .card()
    .creating(&[&SLIVER]);
