// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Pianist {1}{R}{R}
//! Creature — Djinn Bard, 2/1
//!
//! Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Elemental creature
//! token. If that spell's mana value is 5 or greater, create three of those tokens instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Prismari Pianist
static ELEMENTAL: CardDef = Token::ElementalTokenUr11.card();

pub static CARD: CardDef = Printed::PrismariPianist
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&if_else(
            Condition::Compare(
                Amount::ManaValue(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &create_tokens(you(), &ELEMENTAL, 3),
            &create_tokens(you(), &ELEMENTAL, 1),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::That(ReferenceNoun::Token)),
    ])])
    .card()
    .creating(&[&ELEMENTAL]);
