// Generated from the card store by `just card header`: notes go below the end marker.
//! Exsanguinator Cavalry {2}{B}
//! Creature — Vampire Knight, 2/3
//!
//! Menace, lifelink
//! Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter on that
//! creature and create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice
//! this token: Draw a card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ExsanguinatorCavalry
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Knight),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&sequence(&[
        add_counters(that_card(), CounterKind::PlusOne, 1),
        create_tokens(you(), &BLOOD, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&BLOOD]);
