// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Prophet {2}{B}{B}
//! Creature — Vampire Cleric, 2/4
//!
//! Flying
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! At the beginning of your upkeep, if you have the city's blessing, reveal the top card of your
//! library and put it into your hand. Each opponent loses X life and you gain X life, where X is
//! that card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TwilightProphet
    .keywords(Keywords::ASCEND.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                vellum_card::PlayerDesignation::CitysBlessing,
            ))
            .where_x()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                return_to_hand(those()),
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::ManaValue(those()),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(those()),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
