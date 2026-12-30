// Generated from the card store by `just card header`: notes go below the end marker.
//! Collected Conjuring {2}{U}{R}
//! Sorcery
//!
//! Exile the top six cards of your library. You may cast up to two sorcery spells with mana value 3
//! or less from among them without paying their mana costs. Put the exiled cards not cast this way
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = Objects::ExiledThisWay;
const SMALL_SORCERIES: Filter = Filter::All(&[
    Filter::Types(Types::SORCERY),
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
]);

pub static CARD: CardDef = Printed::CollectedConjuring
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&Players::You, 6)),
        may_cast_up_to_on(
            you(),
            matching(&EXILED, Filter::Any),
            &const { CastTerms::FREE.spells(const { &SMALL_SORCERIES }) },
            2,
        ),
        put_into_library(EXILED, LibraryPosition::BottomRandom),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AXE: &str = Card::LavaAxe;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Collected Conjuring offers no sorcery with mana value over 3")
                .interaction(&[AXE])
                .hand(P0, &[Card::CollectedConjuring])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Mountain, Card::Mountain],
                )
                .library(
                    P0,
                    &[
                        AXE,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(Card::CollectedConjuring),
                    Resolve,
                    ME.has_cards(Zone::Exile, 0),
                    ME.deciding(DecisionKind::Priority, 1),
                ]),
        ];
}
