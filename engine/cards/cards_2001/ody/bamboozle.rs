// Generated from the card store by `just card header`: notes go below the end marker.
//! Bamboozle {2}{U}
//! Sorcery
//!
//! Target player reveals the top four cards of their library. You choose two of those cards and put
//! them into that player's graveyard. Put the rest on top of their library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bamboozle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(top_of_library(&target_player(), 4)),
            choose_cards_among(you(), top_of_library(&target_player(), 4), 2),
            Effect::Keyword(&KeywordEffect::BuryThoseRestOnTop {
                among: top_of_library(&target_player(), 4),
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAMBOOZLE: &str = Card::Bamboozle;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the rest end up on top when a chosen card shuffles itself back")
                .interaction(&[Card::DarksteelColossus])
                .battlefield(P0, &[Card::Island; 3])
                // The Island gives the caster a land to play, so the game stops before the
                // opponent draws.
                .hand(P0, &[BAMBOOZLE, Card::Island])
                .library(
                    P1,
                    &[
                        Card::DarksteelColossus,
                        Card::Plains,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(BAMBOOZLE),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.picks(Card::DarksteelColossus),
                    ME.picks(Card::Plains),
                    ME.picks(Card::Mountain),
                    THEM.has(Zone::Graveyard, Card::Plains, 1),
                    THEM.has(Zone::Graveyard, Card::DarksteelColossus, 0),
                    THEM.has_cards(Zone::Library, 6),
                    THEM.library_top(&[Card::Mountain, Card::Swamp]),
                ]),
        ];
}
