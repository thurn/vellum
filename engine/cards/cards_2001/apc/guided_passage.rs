// Generated from the card store by `just card header`: notes go below the end marker.
//! Guided Passage {G}{U}{R}
//! Sorcery
//!
//! Reveal the cards in your library. An opponent chooses from among them a creature card, a land
//! card, and a noncreature, nonland card. You put the chosen cards into your hand. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY: Objects = cards_in(Zone::Library, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::GuidedPassage
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(LIBRARY),
        choose_most_of_each(
            each_opponent(),
            matching(
                &LIBRARY,
                Filter::AnyOf(&[creature(), land(), Filter::All(&[noncreature(), nonland()])]),
            ),
            Prompt::new(Purpose::Choose),
        ),
        return_to_hand(those()),
        shuffle(you()),
    ]))])
    .card();
