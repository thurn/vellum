//! Repeated actions, counts of opponents, counter choices and effects on a whole team, each
//! beside a definition that differs in meaning and so must be worded differently.

use crate::effect::build::{add_counter_of_choice, do_times, modify, permanents, this};
use crate::prelude::you;
use crate::render::{render_ability, render_worded};
use crate::{
    Ability, Amount, Comparison, Condition, CounterKind, Duration, Effect, Filter, Modification,
    Objects, Players, Span, Subtype, Tally, Trigger, TurnStep, Types, Wording,
};

static GAIN: Effect = crate::effect::build::gain_life(you(), 1);

#[test]
fn a_fixed_number_of_passes_is_written_in_words() {
    static FOUR: Effect = do_times(&Amount::Fixed(4), &GAIN);
    static THREE: Effect = do_times(&Amount::Fixed(3), &GAIN);
    assert_eq!(
        render_ability(&Ability::spell().effect(&FOUR)),
        "You gain 1 life four times."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&THREE)),
        "You gain 1 life three times."
    );
}

#[test]
fn a_number_of_passes_the_ability_calls_x_is_defined_after_it() {
    static OPPONENTS: Effect = do_times(
        &Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
        &GAIN,
    );
    static PLAYERS: Effect = do_times(
        &Amount::PlayersWho(Players::EachPlayer, &Condition::All(&[])),
        &GAIN,
    );
    let said = |effect| render_ability(&Ability::spell().where_x().effect(effect));
    assert_eq!(
        said(&OPPONENTS),
        "You gain 1 life X times, where X is the number of opponents you have."
    );
    assert!(!said(&PLAYERS).contains("opponents"));
}

const fn counter_per_opponent(tally: Tally, least: u8) -> Amount {
    Amount::PlayersWho(
        Players::EachOpponent,
        match (tally, least) {
            (Tally::CardsDrawn, 2) => &Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            (Tally::CardsDrawn, _) => &Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            _ => &Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
        },
    )
}

#[test]
fn what_each_opponent_did_is_said_of_that_opponent_and_after_the_counters_place() {
    let said = |count| {
        let effect = Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count,
        };
        render_ability(&Ability::spell().effect(Box::leak(Box::new(effect))))
    };
    assert_eq!(
        said(const { counter_per_opponent(Tally::CardsDrawn, 2) }),
        "Put a +1/+1 counter on this spell for each opponent who drew two or more cards this turn."
    );
    assert!(said(const { counter_per_opponent(Tally::CardsDrawn, 3) }).contains("three or more"));
    assert_eq!(
        said(const { counter_per_opponent(Tally::LandsEntered, 2) }),
        "Put a +1/+1 counter on this spell for each opponent who had two or more lands enter \
         the battlefield under their control this turn."
    );
}

#[test]
fn a_counter_chosen_from_a_list_is_your_choice() {
    static CHOSEN: Effect =
        add_counter_of_choice(this(), &[CounterKind::Reach, CounterKind::Haste]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&CHOSEN)),
        "Put your choice of a reach or haste counter on this spell."
    );
}

#[test]
fn a_shrinking_of_each_creature_outside_a_type_says_all_unless_the_card_says_each() {
    static SHRINK: Effect = modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Vampire)),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    );
    let ability = Ability::triggered(&Trigger::ENTERS).effect(&SHRINK);
    assert!(render_ability(&ability).contains("all non-Vampire creatures get -1/-1"));
    assert!(
        render_worded(&ability, Wording::of(0).says_each())
            .contains("each non-Vampire creature gets -1/-1")
    );
}

#[test]
fn other_permanents_animated_at_each_combat_are_said_together() {
    static OTHERS: Effect = modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Clue),
        ]))),
        &[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Plant),
        ],
        Duration::EndOfTurn,
    );
    const EACH_COMBAT: Trigger = Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer);
    let ability = Ability::triggered(&EACH_COMBAT).effect(&OTHERS);
    assert_eq!(
        render_ability(&ability),
        "At the beginning of each combat, other Clues you control become 6/6 Plant creatures in \
         addition to their other types until end of turn."
    );
    assert!(
        render_worded(&ability, Wording::of(0).says_each())
            .contains("each other Clue you control becomes a 6/6 Plant creature")
    );
}
