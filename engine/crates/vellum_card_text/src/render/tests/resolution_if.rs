//! Where the "if" of a trigger's effect stands: after the instruction when it is asked as the
//! ability resolves, and after the trigger event when it is the intervening one.

use crate::prelude::{
    Ability, Amount, Comparison, Condition, Players, TurnStep, Trigger, draw, gain_life, if_else,
    if_then, you,
};
use crate::render::render_ability;

const AHEAD: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::MoreThan,
    Amount::StartingLife(Players::You),
);

/// Cosmos Elixir's ability.
#[test]
fn a_resolving_if_follows_its_instruction() {
    static ELIXIR: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .effect(&if_else(AHEAD, &draw(you(), 1), &gain_life(you(), 2)));
    assert_eq!(
        render_ability(&ELIXIR),
        "At the beginning of your end step, draw a card if your life total is greater than \
         your starting life total. Otherwise, you gain 2 life."
    );
}

#[test]
fn an_intervening_if_follows_the_trigger_event() {
    static INTERVENING: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .only_if(&AHEAD)
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&INTERVENING),
        "At the beginning of your end step, if your life total is greater than your starting \
         life total, draw a card."
    );
}

#[test]
fn an_if_between_two_forms_of_one_instruction_stays_first() {
    static MORE: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
        &if_else(AHEAD, &gain_life(you(), 3), &gain_life(you(), 1)),
    );
    assert!(render_ability(&MORE).starts_with("At the beginning of your end step, if "));
}

#[test]
fn a_spell_keeps_its_if_first() {
    static SPELL: Ability = Ability::spell().effect(&if_then(AHEAD, &draw(you(), 1)));
    assert!(render_ability(&SPELL).starts_with("If "));
}
