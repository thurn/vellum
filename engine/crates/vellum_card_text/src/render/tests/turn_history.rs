//! What happened earlier in the turn, and "another" permanent, against Oracle text.

use crate::continuous::{LayerSpec, Modification};
use crate::effect::build::{
    discard, draw, exists, gain_life, if_then, permanents, sequence, yours,
};
use crate::prelude::{
    Ability, Amount, Comparison, Condition, Objects, Players, Span, Subtype, Tally, Trigger,
    TurnStep, mana_value_at_least, you,
};
use crate::render::render_ability;
use crate::{Effect, Filter, Keywords};

fn render(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

/// Green Goblin, Revenant.
#[test]
fn a_draw_for_each_discard_starts_its_own_sentence() {
    static REDRAW: Effect = sequence(&[
        discard(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]);
    assert_eq!(
        render(&REDRAW),
        "Discard a card. Then draw a card for each card you've discarded this turn."
    );
}

/// Spider-UK, and the same question with one creature and with none.
#[test]
fn creatures_that_entered_render_as_oracle_clauses() {
    const fn entered(comparison: Comparison, n: u8) -> Condition {
        Condition::Compare(
            Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            comparison,
            Amount::Fixed(n),
        )
    }
    static TWO: Effect = if_then(entered(Comparison::AtLeast, 2), &draw(you(), 1));
    static ONE: Effect = if_then(entered(Comparison::AtLeast, 1), &draw(you(), 1));
    static NONE: Effect = if_then(entered(Comparison::Equal, 0), &draw(you(), 1));
    assert_eq!(
        render(&TWO),
        "If two or more creatures entered the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&ONE),
        "If a creature entered the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&NONE),
        "If no creature entered the battlefield under your control this turn, draw a card."
    );
}

/// Rhino, Barreling Brute, and the same question negated and asked of an opponent.
#[test]
fn a_kind_of_spell_cast_this_turn_renders_as_an_oracle_clause() {
    static YOU: Condition = Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(4));
    static CAST: Effect = if_then(YOU, &gain_life(you(), 1));
    static NOT_CAST: Effect = if_then(Condition::Not(&YOU), &gain_life(you(), 1));
    static OPPONENT: Effect = if_then(
        Condition::CastSpellThisTurn(Players::EachOpponent, &mana_value_at_least(4)),
        &gain_life(you(), 1),
    );
    assert_eq!(
        render(&CAST),
        "If you've cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
    assert_eq!(
        render(&NOT_CAST),
        "If you haven't cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
    assert_eq!(
        render(&OPPONENT),
        "If an opponent has cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
}

/// Doc Ock, Sinister Scientist.
#[test]
fn another_of_a_subtype_renders_as_an_oracle_clause() {
    static HIDDEN: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Villain),
            yours(),
        ]))))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&HIDDEN)),
        "As long as you control another Villain, this permanent has hexproof."
    );
}

/// Insatiable Skittermaw: void's words, with the ability word before them, on no face.
#[test]
fn void_renders_its_ability_word_and_both_halves() {
    static ABILITY: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .only_if(&Condition::VOID)
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Void — At the beginning of your end step, if a nonland permanent left the battlefield \
         this turn or a spell was warped this turn, draw a card."
    );
}

/// Each half of void asked of one player, and asked not to have happened.
#[test]
fn nonlands_that_left_and_warped_spells_render_for_one_player() {
    const fn asks(who: Players, tally: Tally, comparison: Comparison, n: u8) -> Condition {
        Condition::Compare(
            Amount::Tally(who, tally, Span::ThisTurn),
            comparison,
            Amount::Fixed(n),
        )
    }
    static LEFT: Effect = if_then(
        asks(Players::You, Tally::NonlandsLeft, Comparison::AtLeast, 1),
        &draw(you(), 1),
    );
    static NONE_LEFT: Effect = if_then(
        asks(
            Players::EachPlayer,
            Tally::NonlandsLeft,
            Comparison::Equal,
            0,
        ),
        &draw(you(), 1),
    );
    static WARPED: Effect = if_then(
        asks(Players::You, Tally::SpellsWarped, Comparison::AtLeast, 1),
        &draw(you(), 1),
    );
    static NONE_WARPED: Effect = if_then(
        asks(Players::You, Tally::SpellsWarped, Comparison::Equal, 0),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&LEFT),
        "If a nonland permanent left the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&NONE_LEFT),
        "If no nonland permanent left the battlefield this turn, draw a card."
    );
    assert_eq!(
        render(&WARPED),
        "If you warped a spell this turn, draw a card."
    );
    assert_eq!(
        render(&NONE_WARPED),
        "If you didn't warp a spell this turn, draw a card."
    );
}

/// The permanents a filter accepts that entered, as an amount and compared with a number.
#[test]
fn matching_permanents_that_entered_render_as_an_amount_and_a_condition() {
    const RIDES: Filter = Filter::AnyOf(&[
        Filter::Subtype(Subtype::Mount),
        Filter::Subtype(Subtype::Vehicle),
    ]);
    const ENTERED: Amount =
        Amount::Tally(Players::You, Tally::EnteredMatching(&RIDES), Span::ThisTurn);
    static DRAWS: Effect = Effect::Draw {
        player: Players::You,
        count: ENTERED,
    };
    static IF_TWO: Effect = if_then(
        Condition::Compare(ENTERED, Comparison::AtLeast, Amount::Fixed(2)),
        &draw(you(), 1),
    );
    static IF_NONE: Effect = if_then(
        Condition::Compare(ENTERED, Comparison::Equal, Amount::Fixed(0)),
        &draw(you(), 1),
    );
    static ABILITIES: [Ability; 3] = [
        Ability::spell().effect(&DRAWS),
        Ability::spell().effect(&IF_TWO),
        Ability::spell().effect(&IF_NONE),
    ];
    let [draws, if_two, if_none] = ABILITIES.each_ref().map(render_ability);
    assert_eq!(
        draws,
        "Draw a number of cards equal to the number of Mounts and/or Vehicles that entered the \
         battlefield under your control this turn."
    );
    assert_eq!(
        if_two,
        "If two or more Mounts and/or Vehicles entered the battlefield under your control this \
         turn, draw a card."
    );
    assert_eq!(
        if_none,
        "If no Mount or Vehicle entered the battlefield under your control this turn, draw a card."
    );
}

/// Freerunning's question (Eagle Vision), as a condition of its own.
#[test]
fn combat_damage_dealt_with_a_creature_renders_with_its_source() {
    static ASSASSIN: Filter = Filter::Subtype(Subtype::Assassin);
    const fn dealt(players: Players) -> Condition {
        Condition::DealtCombatDamageWith {
            players,
            sources: &ASSASSIN,
        }
    }
    static YOU: Condition = dealt(Players::You);
    static IF_YOU: Effect = if_then(dealt(Players::You), &draw(you(), 1));
    static IF_NOT: Effect = if_then(Condition::Not(&YOU), &draw(you(), 1));
    static IF_OPPONENT: Effect = if_then(dealt(Players::EachOpponent), &draw(you(), 1));
    assert_eq!(
        render(&IF_YOU),
        "If you dealt combat damage to a player this turn with an Assassin, draw a card."
    );
    assert_eq!(
        render(&IF_NOT),
        "If you didn't deal combat damage to a player this turn with an Assassin, draw a card."
    );
    assert_eq!(
        render(&IF_OPPONENT),
        "If an opponent dealt combat damage to a player this turn with an Assassin, draw a card."
    );
}
