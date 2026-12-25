// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Fiend {4}{B}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever this creature deals damage to a creature, this creature deals 3 damage to that
//! creature's controller and 3 damage to you.
// End of the generated card header.
// Provisional (unread 2d08a8e48c69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BellowingFiend
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&sequence(&[
        deal_damage_to(controller_of(that_card()), 3),
        deal_damage_to(you(), 3),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
