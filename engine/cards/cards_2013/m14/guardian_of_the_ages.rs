// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Ages {7}
//! Artifact Creature — Golem, 7/7
//!
//! Defender (This creature can't attack.)
//! When a creature attacks you or a planeswalker you control, if this creature has defender, it
//! loses defender and gains trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::GuardianOfTheAges
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Attacks,
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackingYouOrYourPlaneswalkers,
        ])),
    ))
    .only_if(&Condition::Is(
        Objects::This,
        Filter::Keywords(Keywords::DEFENDER),
    ))
    .effect(&modify(
        this(),
        &[
            Modification::LoseKeywords(Keywords::DEFENDER),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::Indefinite,
    ))])
    .card();
