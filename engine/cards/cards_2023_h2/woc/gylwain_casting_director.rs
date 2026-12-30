// Generated from the card store by `just card header`: notes go below the end marker.
//! Gylwain, Casting Director {1}{G}{W}
//! Legendary Creature — Human Bard, 2/3
//!
//! Whenever Gylwain or another nontoken creature you control enters, choose one —
//! • Create a Royal Role token attached to that creature.
//! • Create a Sorcerer Role token attached to that creature.
//! • Create a Monster Role token attached to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, ROYAL_ROLE, SORCERER_ROLE, create_role};

/// "Gylwain or another nontoken creature you control".
const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &Effect::Keyword(&create_role(&ROYAL_ROLE, Objects::TriggeredOn)),
        &[],
    ),
    Mode::new(
        &Effect::Keyword(&create_role(&SORCERER_ROLE, Objects::TriggeredOn)),
        &[],
    ),
    Mode::new(
        &Effect::Keyword(&create_role(&MONSTER_ROLE, Objects::TriggeredOn)),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::GylwainCastingDirector
    .abilities(&[Ability::triggered(&ENTERS).choosing(&MODES)])
    .card()
    .creating(&[&ROYAL_ROLE, &SORCERER_ROLE, &MONSTER_ROLE]);
