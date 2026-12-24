// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Squadron {5}
//! Artifact Creature — Thopter, 0/0
//!
//! Flying
//! This creature enters with three +1/+1 counters on it.
//! {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Thopter artifact creature
//! token with flying. Activate only as a sorcery.
//! {1}, Sacrifice another Thopter: Put a +1/+1 counter on this creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread bd8cfc452a78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thopter Squadron
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ThopterSquadron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Subtype(
                Subtype::Thopter,
            ))],
        ))
        .as_a_sorcery()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
