// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse of Tomorrow
//! Sorcery
//!
//! Suspend 3—{R}{R}
//! Shuffle all permanents you own into your library, then reveal that many cards from the top of
//! your library. Put all non-Aura permanent cards revealed this way onto the battlefield, then do
//! the same for Aura cards, then put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const PERMANENTS_YOU_OWN: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Owned(&Players::You),
};
const REVEALED: Objects = Objects::RevealedBy(&Players::You);
const NON_AURA_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Not(&Filter::Subtype(Subtype::Aura)),
]);
const AURA: Filter = Filter::Subtype(Subtype::Aura);

pub static CARD: CardDef = Printed::GlimpseOfTomorrow
    .abilities(&[
        Ability::suspend(3, mana("{R}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&sequence(&[
            Effect::ShuffleInto {
                player: Players::You,
                cards: PERMANENTS_YOU_OWN,
            },
            reveal(Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::ThatMany,
            }),
            put_onto_battlefield(&PutOnto {
                under: Some(Players::You),
                ..onto_battlefield(matching(&REVEALED, NON_AURA_PERMANENT))
            }),
            put_onto_battlefield(&PutOnto {
                under: Some(Players::You),
                ..onto_battlefield(matching(&REVEALED, AURA))
            }),
            put_into_library(REVEALED, LibraryPosition::BottomRandom),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
