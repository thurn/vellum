//! Which card drawn a trigger is about.

use super::super::words::ordinal;
use crate::continuous::Draws;
use crate::effect::Players;

/// The card a draw trigger is about: "a card", "a card except the first one you draw in each
/// of your draw steps", "your third card each turn".
pub(in crate::render) fn drawn_card(draws: Draws, whose: Players) -> String {
    match (draws, whose) {
        (Draws::Each, _) => "a card".to_owned(),
        (Draws::ExceptFirstInDrawStep, Players::You) => {
            "a card except the first one you draw in each of your draw steps".to_owned()
        }
        (Draws::ExceptFirstInDrawStep, _) => {
            "a card except the first one they draw in each of their draw steps".to_owned()
        }
        (Draws::FirstInDrawStep, Players::You) => {
            "your first card during each of your draw steps".to_owned()
        }
        (Draws::FirstInDrawStep, _) => {
            "their first card during each of their draw steps".to_owned()
        }
        (Draws::Nth(n), Players::You) => format!("your {} card each turn", ordinal(n)),
        (Draws::Nth(n), _) => format!("their {} card each turn", ordinal(n)),
        (Draws::FirstTo(n), whose) => {
            let their = if whose == Players::You {
                "your"
            } else {
                "their"
            };
            let places: Vec<String> = (1..=n).map(ordinal).collect();
            format!("{their} {} card each turn", places.join(" or "))
        }
        (Draws::FirstExceptDrawStepFirst, _) => {
            "the first card that would be drawn each turn outside a draw step".to_owned()
        }
        (Draws::FirstEachTurn, _) => "the first card that would be drawn each turn".to_owned(),
        (Draws::FromCyclingOtherNonland, _) => {
            "a card from a cycling ability of another nonland card".to_owned()
        }
    }
}
