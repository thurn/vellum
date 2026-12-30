//! The card types among the permanents a player sacrificed this turn, against Oracle text.

use crate::Effect;
use crate::effect::build::{draw, if_then};
use crate::prelude::{Ability, Amount, Comparison, Condition, Players, Span, Tally, you};
use crate::render::render_ability;

fn render(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

const TYPES: Amount = Amount::Tally(Players::You, Tally::SacrificedTypes, Span::ThisTurn);

#[test]
fn a_count_and_comparisons_render_as_oracle_clauses() {
    static EACH: Effect = Effect::Draw {
        player: you(),
        count: TYPES,
    };
    static ONE: Effect = if_then(
        Condition::Compare(TYPES, Comparison::AtLeast, Amount::Fixed(1)),
        &draw(you(), 1),
    );
    static THREE: Effect = if_then(
        Condition::Compare(TYPES, Comparison::AtLeast, Amount::Fixed(3)),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&EACH),
        "Draw a card for each card type among permanents you've sacrificed this turn."
    );
    assert_eq!(
        render(&ONE),
        "If you sacrificed a permanent this turn, draw a card."
    );
    assert_eq!(
        render(&THREE),
        "If there are three or more card types among permanents you've sacrificed this turn, draw a card."
    );
}
