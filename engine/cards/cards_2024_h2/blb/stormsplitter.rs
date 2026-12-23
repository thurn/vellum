// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormsplitter {3}{R}
//! Creature — Otter Wizard, 1/4
//!
//! Haste
//! Whenever you cast an instant or sorcery spell, create a token that's a copy of this creature.
//! Exile that token at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stormsplitter
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[create_copy(you(), this()), delay_with(1, those())],
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();
