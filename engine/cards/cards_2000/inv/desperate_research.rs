// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Research {1}{B}
//! Sorcery
//!
//! Choose a card name other than a basic land card name. Reveal the top seven cards of your library
//! and put all of them with that name into your hand. Exile the rest.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_A_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    land(),
]));
const THEM: Objects = Objects::RevealedBy(&Players::You);
const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);

pub static CARD: CardDef = Printed::DesperateResearch
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_name_among(you(), &NOT_A_BASIC_LAND),
        reveal(top_of_library(&Players::You, 7)),
        return_to_hand(matching(&THEM, NAMED)),
        exile(matching(&THEM, Filter::Not(&NAMED))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
