// Generated from the card store by `just card header`: notes go below the end marker.
//! Revivify {2}{W}
//! Instant
//!
//! Roll a d20 and add the number of creature cards in your graveyard that were put there from the
//! battlefield this turn.
//! 1—14 | Return all creature cards in your graveyard that were put there from the battlefield this
//! turn to your hand.
//! 15+ | Return those cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Creature cards in your graveyard that were put there from the battlefield this turn".
const FALLEN: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::PutIntoGraveyardThisTurn {
            from: Some(Zone::Battlefield),
        },
    ]),
);

pub static CARD: CardDef = Printed::Revivify
    .abilities(&[Ability::spell().effect(&Effect::roll_d_plus(
        20,
        Amount::Count(&FALLEN),
        &[Effect::result_table(&[
            row(1, 14, &[return_to_hand(FALLEN)]),
            row_up(15, &[return_to_battlefield(FALLEN)]),
        ])],
    ))])
    .card();
