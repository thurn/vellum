// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Powder {3}
//! Artifact
//!
//! {T}: Add {C}.
//! Any time you could mulligan and this card is in your hand, you may exile all the cards from your
//! hand, then draw that many cards. (You can do this in addition to taking mulligans.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumPowder
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::any_time_you_could_mulligan(&sequence(&[
            exile(hand_of(&you())),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POWDER: &str = Card::SerumPowder;
    const FOREST: &str = Card::Forest;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Serum Powder exiles the opening hand and draws as many cards")
                .pregame(P0)
                .library(
                    P0,
                    &[
                        POWDER, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, SWAMP, SWAMP,
                        SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
                    ],
                )
                .library(P1, &[FOREST; 10])
                .actions(&[
                    ME.chooses(DecisionKind::KeepOrMulligan, POWDER),
                    ME.answers(DecisionKind::KeepOrMulligan, Pick::Keep),
                    THEM.answers(DecisionKind::KeepOrMulligan, Pick::Keep),
                    ME.has(Zone::Hand, SWAMP, 7),
                    ME.has(Zone::Exile, POWDER, 1),
                    ME.has(Zone::Exile, FOREST, 6),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
