// Generated from the card store by `just card header`: notes go below the end marker.
//! Khan, Despot by Design {4}{R}
//! Legendary Creature — Human Rogue, 5/4
//!
//! Trample
//! When Khan enters, he deals 1 damage to each opponent and each creature your opponents control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhanDespotByDesign
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Both(
            each_opponent(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
