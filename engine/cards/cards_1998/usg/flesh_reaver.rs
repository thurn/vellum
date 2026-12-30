// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh Reaver {1}{B}
//! Creature — Phyrexian Horror, 4/4
//!
//! Whenever this creature deals damage to a creature or opponent, this creature deals that much
//! damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const CREATURE: Filter = creature();

/// "Deals damage to a creature or opponent": either recipient triggers the one ability.
const DAMAGES: Trigger =
    Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Permanent(&CREATURE))
        .also(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT);

pub static CARD: CardDef = Printed::FleshReaver
    .abilities(&[Ability::triggered(&DAMAGES).effect(&Effect::DealDamage {
        to: Recipients::Players(you()),
        amount: Amount::Carried,
    })])
    .card();
