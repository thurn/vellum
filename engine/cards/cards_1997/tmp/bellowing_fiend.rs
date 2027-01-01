// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Fiend {4}{B}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever this creature deals damage to a creature, this creature deals 3 damage to that
//! creature's controller and 3 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BellowingFiend
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
        from: this(),
        parts: &[
            (
                Recipients::Players(controller_of(that_card())),
                Amount::Fixed(3),
            ),
            (Recipients::Players(you()), Amount::Fixed(3)),
        ],
    }))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
