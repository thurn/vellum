// Generated from the card store by `just card header`: notes go below the end marker.
//! Over the Top {5}{R}{R}
//! Sorcery
//!
//! Each player reveals a number of cards from the top of their library equal to the number of
//! nonland permanents they control, puts all permanent cards they revealed this way onto the
//! battlefield, and puts the rest into their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const NONLAND_COUNT: Amount =
    Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, nonland()));
const REVEALED: Objects = Objects::RevealedBy(&Players::ThatPlayer);

pub static CARD: CardDef = Printed::OverTheTop
    .abilities(&[Ability::spell().effect(&for_each_player(
        Players::EachPlayer,
        &sequence(&[
            reveal(Objects::LibraryTop {
                players: &Players::ThatPlayer,
                count: &NONLAND_COUNT,
            }),
            put_onto_battlefield(&PutOnto {
                objects: matching(&REVEALED, Filter::Types(Types::PERMANENT)),
                under: Some(Players::ThatPlayer),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            put_into_graveyard(except_those(&REVEALED)),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
