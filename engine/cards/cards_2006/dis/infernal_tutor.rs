// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Tutor {1}{B}
//! Sorcery
//!
//! Reveal a card from your hand. Search your library for a card with the same name as that card,
//! reveal it, put it into your hand, then shuffle.
//! Hellbent — If you have no cards in hand, instead search your library for a card, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);

const NAMED: Effect = sequence(&[
    choose(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Any),
        Prompt::new(Purpose::Choose).most(1),
    ),
    reveal(those()),
    search(
        you(),
        Filter::SameNameAs(&Objects::Those),
        Found::RevealToHand,
    ),
]);

pub static CARD: CardDef = Printed::InfernalTutor
    .abilities(&[Ability::spell().effect(&if_else(
        NO_CARDS,
        &search(you(), Filter::Any, Found::ToHand),
        &NAMED,
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Hellbent")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
