use crate::prelude::{
    Ability, Amount, Effect, Objects, Players, draw, each_opponent, gain_life, you,
};
use crate::render::render_ability;
use crate::trigger::Trigger;

/// The trigger of Faerie Mastermind's "Whenever an opponent draws their second card each turn,
/// you draw a card.", and of Tamiyo, Inquisitive Student's third card.
#[test]
fn an_nth_draw_trigger_renders_as_its_oracle_sentence() {
    static OPPONENTS: Trigger = Trigger::draws_nth(Players::EachOpponent, 2);
    static YOURS: Trigger = Trigger::draws_nth(Players::You, 3);
    static DRAW: Effect = draw(you(), 1);
    static GAIN: Effect = gain_life(you(), 1);
    assert_eq!(
        render_ability(&Ability::triggered(&OPPONENTS).effect(&GAIN)),
        "Whenever an opponent draws their second card each turn, you gain 1 life."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&YOURS).effect(&DRAW)),
        "Whenever you draw your third card each turn, draw a card."
    );
}

/// The cards in a hand drawn this turn, as Sylvan Library's "cards in your hand drawn this
/// turn" names them.
#[test]
fn cards_drawn_this_turn_render_with_their_hand() {
    static LOSE: Effect = Effect::LoseLife {
        player: each_opponent(),
        amount: Amount::Times(1, &Amount::Count(&Objects::DrawnThisTurn(&Players::You))),
    };
    let text = render_ability(&Ability::spell().effect(&LOSE));
    assert_eq!(
        text,
        "Each opponent loses 1 life for each card in your hand drawn this turn."
    );
}

/// Narset, Parter of Veils' "Each opponent can't draw more than one card each turn.", and
/// Spirit of the Labyrinth's "Each player can't draw more than one card each turn."
#[test]
fn a_limit_of_one_draw_each_turn_renders_as_its_oracle_sentence() {
    use crate::prelude::{Governed, PlayerRules, RuleChange, When};
    static OPPONENTS: RuleChange = RuleChange {
        players: Players::EachOpponent,
        what: Governed::Player(PlayerRules::ONE_DRAW_EACH_TURN),
        when: When::AsUsual,
    };
    static EVERYONE: RuleChange = RuleChange {
        players: Players::EachPlayer,
        ..OPPONENTS
    };
    assert_eq!(
        render_ability(&Ability::rule_change(&OPPONENTS)),
        "Each opponent can't draw more than one card each turn."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&EVERYONE)),
        "Each player can't draw more than one card each turn."
    );
}

/// Echo Inspector's "When this creature enters, it connives.": the trigger has named the
/// creature, so the keyword action says "it".
#[test]
fn a_self_enters_trigger_says_it_connives() {
    static CONNIVE: Effect = crate::prelude::connives(Objects::This);
    assert_eq!(
        render_ability(&crate::prelude::when_enters(&CONNIVE)),
        "When this permanent enters, it connives. (Draw a card, then discard a card. If you \
         discarded a nonland card, put a +1/+1 counter on this creature.)"
    );
}
