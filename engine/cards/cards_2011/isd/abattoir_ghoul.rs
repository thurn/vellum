// Generated from the card store by `just card header`: notes go below the end marker.
//! Abattoir Ghoul {3}{B}
//! Creature — Zombie, 3/2
//!
//! First strike
//! Whenever a creature dealt damage by this creature this turn dies, you gain life equal to that
//! creature's toughness.
// End of the generated card header.
// Provisional (unread 04dfd9c9c442, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::AbattoirGhoul
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::TriggeredOn),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
