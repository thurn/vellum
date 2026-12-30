// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Cache {2}{U}
//! Sorcery
//!
//! Draw three cards, then put two cards from your hand both on top of your library or both on the
//! bottom of your library.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BOTTOM: Effect = sequence(&[
    choose_hand_count(&Players::You, Amount::Fixed(2)),
    Effect::PutIntoLibrary {
        objects: those(),
        position: LibraryPosition::BottomAnyOrder,
    },
]);

pub static CARD: CardDef = Printed::DreamCache
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        one_of(&[put_back(you(), 2), BOTTOM]),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::DreamCache;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two cards go together to the bottom of the library")
                .battlefield(P0, &[Card::Island; 3])
                .hand(P0, &[SPELL, Card::Swamp, Card::Mountain])
                .library(P0, &[Card::Island; 4])
                .actions(&[
                    ME.casts(SPELL),
                    Resolve,
                    ME.chooses_form(1),
                    ME.chooses(DecisionKind::ChooseObject, Card::Swamp),
                    ME.chooses(DecisionKind::ChooseObject, Card::Mountain),
                    // The two cards go on the bottom in the order their owner picks.
                    ME.chooses(DecisionKind::ChooseObject, Card::Swamp),
                    ME.has(Zone::Hand, Card::Island, 3),
                    ME.has_cards(Zone::Hand, 3),
                    ME.has_cards(Zone::Library, 3),
                    ME.has(Zone::Library, Card::Swamp, 1),
                    ME.has(Zone::Library, Card::Mountain, 1),
                    ME.has(Zone::Hand, Card::Swamp, 0),
                    // The next draw takes the Island that stayed above the two cards.
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.has(Zone::Hand, Card::Swamp, 0),
                    ME.has(Zone::Hand, Card::Mountain, 0),
                ]),
        ];
}
