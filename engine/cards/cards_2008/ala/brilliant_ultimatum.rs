// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Ultimatum {W}{W}{U}{U}{U}{B}{B}
//! Sorcery
//!
//! Exile the top five cards of your library. An opponent separates those cards into two piles. You
//! may play lands and cast spells from one of those piles. If you cast a spell this way, you cast
//! it without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantUltimatum
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 5)),
        // Both piles stay in exile: the move there is how the engine writes a pile.
        Effect::Choice(ChoiceEffect::SeparateObjects {
            objects: Objects::Those,
            separator: Players::EachOpponent,
            chooser: Players::You,
            chosen_zone: Zone::Exile,
            chosen_under_chooser: false,
            other_zone: Zone::Exile,
        }),
        may_play_any_number_free(you(), those()),
    ]))])
    .card();
