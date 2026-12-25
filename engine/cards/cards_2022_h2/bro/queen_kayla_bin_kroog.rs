// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen Kayla bin-Kroog {1}{R}{W}
//! Legendary Creature — Human Noble, 2/3
//!
//! {4}, {T}: Discard all the cards in your hand, then draw that many cards. You may choose an
//! artifact or creature card with mana value 1 you discarded this way, then do the same for
//! artifact or creature cards with mana values 2 and 3. Return those cards to the battlefield.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact or creature card with mana value [n]".
macro_rules! of_mana_value {
    ($n:literal) => {
        Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            mana_value_is($n),
        ])
    };
}

/// One card of each mana value, or none.
const EACH_MANA_VALUE: Filter =
    Filter::AnyOf(&[of_mana_value!(1), of_mana_value!(2), of_mana_value!(3)]);

pub static CARD: CardDef = Printed::QueenKaylaBinKroog
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
                Effect::ChooseCards {
                    player: you(),
                    among: Objects::Matching(&Objects::Discarded, EACH_MANA_VALUE),
                    count: Amount::Fixed(3),
                    limit: PickLimit::OneOfEach,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
                },
                return_to_battlefield(those()),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KAYLA: &str = Card::QueenKaylaBinKroog;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Queen Kayla bin-Kroog: one discarded card of each mana value returns")
        .interaction(&[
            Card::SolRing,
            Card::LlanowarElves,
            Card::MindStone,
            Card::ChromaticLantern,
        ])
        .battlefield(
            P0,
            &[
                KAYLA,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(
            P0,
            &[
                Card::SolRing,
                Card::LlanowarElves,
                Card::MindStone,
                Card::ChromaticLantern,
            ],
        )
        .library(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            ME.activates(KAYLA, 0),
            Resolve,
            ME.picks_up_to(Card::SolRing),
            ME.picks_up_to(Card::MindStone),
            ME.picks_up_to(Card::ChromaticLantern),
            ME.controls(Card::SolRing, 1),
            ME.controls(Card::MindStone, 1),
            ME.controls(Card::ChromaticLantern, 1),
            ME.has(Zone::Graveyard, Card::LlanowarElves, 1),
            ME.has(Zone::Hand, Card::Island, 4),
        ])];
}
