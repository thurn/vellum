// Generated from the card store by `just card header`: notes go below the end marker.
//! Firja, Judge of Valor {2}{W}{B}{B}
//! Legendary Creature — Angel Cleric, 2/4
//!
//! Flying, lifelink
//! Whenever you cast your second spell each turn, look at the top three cards of your library. Put
//! one of them into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirjaJudgeOfValor
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&dig_choose(
        you(),
        3,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .card();
