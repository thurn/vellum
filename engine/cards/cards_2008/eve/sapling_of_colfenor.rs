// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapling of Colfenor {3}{B/G}{B/G}
//! Legendary Creature — Treefolk Shaman, 2/5
//!
//! Indestructible
//! Whenever Sapling of Colfenor attacks, reveal the top card of your library. If it's a creature
//! card, you gain life equal to that card's toughness, lose life equal to its power, then put it
//! into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaplingOfColfenor
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[whenever_attacks(&sequence(&[
        reveal(top_of_library(&you(), 1)),
        if_then(
            Condition::Is(top_of_library(&you(), 1), Filter::Types(Types::CREATURE)),
            &sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(top_of_library(&you(), 1)),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Power(top_of_library(&you(), 1)),
                },
                return_to_hand(top_of_library(&you(), 1)),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then]).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .card();
