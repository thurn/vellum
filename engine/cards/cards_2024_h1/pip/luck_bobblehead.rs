// Generated from the card store by `just card header`: notes go below the end marker.
//! Luck Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a
//! tapped Treasure token for each even result. If you rolled 6 exactly seven times, you win the
//! game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LuckBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .where_x()
            .effect(&Effect::roll_dice(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Bobblehead),
                    Filter::Whose(&Players::You),
                ]))),
                6,
                &[
                    each_even(&[create_tokens_arriving(
                        you(),
                        &TREASURE,
                        Amount::ThatMany,
                        Arrival::TAPPED,
                    )]),
                    rolled_exactly(6, 7, &[win_game(you())]),
                ],
            )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LUCK: &str = Card::LuckBobblehead;
    const TREASURE: &str = "Treasure Token";

    /// One Island pays for the ability of one of the Bobbleheads on `battlefield`.
    const fn rolling(
        title: &'static str,
        rolls: &'static [u8],
        battlefield: &'static [&'static str],
        actions: &'static [Action],
    ) -> Scenario {
        Scenario::new(title)
            .rolls(rolls)
            .battlefield(P0, battlefield)
            .actions(actions)
    }

    pub const SCENARIOS: &[Scenario] = &[
        rolling(
            "Luck Bobblehead makes a Treasure for each even result",
            &[2, 3, 6],
            &[Card::Island, LUCK, LUCK, LUCK],
            &[ME.activates(LUCK, 1), Resolve, ME.controls(TREASURE, 2)],
        ),
        rolling(
            "Seven sixes win the game",
            &[6; 7],
            &[Card::Island, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK],
            &[ME.activates(LUCK, 1), Resolve, wins(ME)],
        ),
        rolling(
            "Six sixes do not win the game",
            &[6, 6, 6, 5, 6, 6, 6],
            &[Card::Island, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK],
            &[ME.activates(LUCK, 1), Resolve, ME.controls(TREASURE, 6)],
        ),
        rolling(
            "Eight sixes do not win the game",
            &[6; 8],
            &[Card::Island, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK, LUCK],
            &[ME.activates(LUCK, 1), Resolve, ME.controls(TREASURE, 8)],
        ),
        // Pixie Guide's extra die is ignored, so the eighth six "is considered to have never
        // happened".
        rolling(
            "Seven sixes win the game beside an ignored eighth",
            &[6; 8],
            &[
                Card::Island,
                Card::PixieGuide,
                LUCK,
                LUCK,
                LUCK,
                LUCK,
                LUCK,
                LUCK,
                LUCK,
            ],
            &[ME.activates(LUCK, 1), Resolve, wins(ME)],
        )
        .interaction(&[Card::PixieGuide]),
    ];
}
