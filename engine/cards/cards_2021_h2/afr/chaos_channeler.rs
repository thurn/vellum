// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Channeler {2}{R}{R}
//! Creature — Human Shaman, 4/3
//!
//! Wild Magic Surge — Whenever this creature attacks, roll a d20.
//! 1—9 | Exile the top card of your library. You may play it this turn.
//! 10—19 | Exile the top two cards of your library. You may play them this turn.
//! 20 | Exile the top three cards of your library. You may play them this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn exile_and_play(count: u8) -> [Effect; 2] {
    [
        exile(top_of_library(&Players::You, count)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]
}

pub static CARD: CardDef = Printed::ChaosChanneler
    .flavor_words(&[FlavorWord::new(0, "Wild Magic Surge")])
    .abilities(&[whenever_attacks(&Effect::roll_d(
        20,
        &[
            row(1, 9, &exile_and_play(1)),
            row(10, 19, &exile_and_play(2)),
            row(20, 20, &exile_and_play(3)),
        ],
    ))])
    .card();
