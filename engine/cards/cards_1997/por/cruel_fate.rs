// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Fate {4}{U}
//! Sorcery
//!
//! Look at the top five cards of target opponent's library. Put one of those cards into that
//! player's graveyard and the rest on top of their library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Players = target_player();

pub static CARD: CardDef = Printed::CruelFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&THEIRS, 5)),
            choose_cards_among(you(), top_of_library(&THEIRS, 5), 1),
            Effect::Keyword(&KeywordEffect::BuryThoseRestOnTop {
                among: top_of_library(&THEIRS, 5),
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FATE: &str = Card::CruelFate;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the rest end up on top when the chosen card shuffles itself back")
                .interaction(&[Card::Progenitus])
                .battlefield(P0, &[Card::Island; 5])
                .hand(P0, &[FATE])
                .library(
                    P1,
                    &[
                        Card::Progenitus,
                        Card::Plains,
                        Card::Swamp,
                        Card::Mountain,
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(FATE),
                    Resolve,
                    ME.picks(Card::Progenitus),
                    ME.picks(Card::Forest),
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Swamp),
                    THEM.has(Zone::Graveyard, Card::Progenitus, 0),
                    THEM.has(Zone::Graveyard, Card::Progenitus, 0),
                    // The game runs on to their draw step, which takes the top card.
                    THEM.has(Zone::Hand, Card::Forest, 1),
                    THEM.has_cards(Zone::Library, 7),
                    THEM.library_top(&[Card::Mountain, Card::Swamp, Card::Plains]),
                ]),
        ];
}
