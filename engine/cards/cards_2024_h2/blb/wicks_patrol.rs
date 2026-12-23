// Generated from the card store by `just card header`: notes go below the end marker.
//! Wick's Patrol {4}{B}{B}
//! Creature — Rat Warlock, 5/3
//!
//! When this creature enters, mill three cards. When you do, target creature an opponent controls
//! gets -X/-X until end of turn, where X is the greatest mana value among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST: Amount = Amount::Greatest(
    Stat::ManaValue,
    &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
);

pub static CARD: CardDef = Printed::WicksPatrol
    .abilities(&[
        when_enters(&sequence(&[mill(you(), 3), reflexive_always(1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &GREATEST,
                    toughness: &GREATEST,
                    signs: PtSigns::Minus,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .card();
