// Generated from the card store by `just card header`: notes go below the end marker.
//! Guff Rewrites History {2}{R}
//! Instant
//!
//! For each player, choose target nonenchantment, nonland permanent that player controls. Those
//! permanents' owners shuffle them into their libraries. Each player who controlled one of those
//! permanents exiles cards from the top of their library until they exile a nonland card, then puts
//! the rest on the bottom of their library in a random order. Each player may cast the nonland card
//! they exiled without paying its mana cost.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const HISTORY: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
    Filter::Not(&Filter::Types(Types::LAND)),
]);

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

/// The cards "they exiled", of the player the instruction is being done for.
const THEIRS: Objects = Objects::MovedForPlayer(&Players::ThatPlayer);

pub static CARD: CardDef = Printed::GuffRewritesHistory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(HISTORY).one_for_each_player())
        .effect(&sequence(&[
            shuffle_into(Players::OwnerOf(Objects::Target(SpecIx::new(0))), target()),
            for_each_player(
                Players::ControllerOf(Objects::Those),
                &sequence(&[
                    Effect::ExileUntil {
                        player: that_player(),
                        matching: ExileMatch::Card {
                            filter: NONLAND,
                            below: None,
                        },
                        when_found: &sequence(&[]),
                    },
                    put_into_library(
                        Objects::Matching(&THEIRS, Filter::Types(Types::LAND)),
                        LibraryPosition::BottomRandom,
                    ),
                ]),
            ),
            for_each_player(
                Players::EachPlayer,
                &may_cast_free(that_player(), Objects::Matching(&THEIRS, NONLAND)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
