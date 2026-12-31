// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Gambit {1}{R}
//! Sorcery
//!
//! Each player chooses a card in their hand. Then each player reveals their chosen card. The owner
//! of each creature card revealed this way with the lowest mana value puts it onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards among the revealed ones.
const REVEALED_CREATURES: Objects =
    Objects::Matching(&Objects::Those, Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::StrongholdGambit
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &choose_cards_among(
                that_player(),
                cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any),
                1,
            ),
        ),
        reveal(those()),
        put_onto_battlefield(&onto_battlefield(Objects::Matching(
            &Objects::Those,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(&Amount::Least(Stat::ManaValue, &REVEALED_CREATURES)),
                },
            ]),
        ))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
