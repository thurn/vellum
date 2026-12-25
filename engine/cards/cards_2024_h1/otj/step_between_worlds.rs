// Generated from the card store by `just card header`: notes go below the end marker.
//! Step Between Worlds {3}{U}{U}
//! Sorcery
//!
//! Each player may shuffle their hand and graveyard into their library. Each player who does draws
//! seven cards. Exile Step Between Worlds.
//! Plot {4}{U}{U} (You may pay {4}{U}{U} and exile this card from your hand. Cast it as a sorcery
//! on a later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player may shuffle their hand and graveyard into their library. Each player who does
/// draws seven cards."
static SHUFFLE_AND_DRAW: Effect = may(
    that_player(),
    &sequence(&[
        shuffle_into(
            that_player(),
            Objects::CardsIn {
                players: &that_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(that_player(), 7),
    ]),
);

pub static CARD: CardDef = Printed::StepBetweenWorlds
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            for_each_player(each_player(), &SHUFFLE_AND_DRAW),
            exile(this()),
        ])),
        Ability::plot(mana("{4}{U}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
