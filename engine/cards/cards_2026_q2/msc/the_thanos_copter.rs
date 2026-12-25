// Generated from the card store by `just card header`: notes go below the end marker.
//! The Thanos-Copter {6}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Flying, haste
//! When The Thanos-Copter enters, Vehicles you control become artifact creatures until end of turn.
//! Whenever a Vehicle you control deals combat damage to a player, draw a card.
//! Crew 2
// End of the generated card header.
// Provisional (unread d19790ce004a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::TheThanosCopter
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vehicle),
            ])),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Vehicle),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        Ability::crew(2),
    ])
    .card();
