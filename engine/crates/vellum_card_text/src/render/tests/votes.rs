//! Votes, against the Oracle text of cards that hold them.

use crate::prelude::*;
use crate::render::render_ability;

/// A trigger on no face, so "this permanent". The votes for each option are counted apart.
#[test]
fn a_vote_says_its_options_and_what_each_vote_does() {
    static ABILITY: Ability = Ability::triggered(&Trigger::ENTERS).effect(&Effect::vote(
        &["sprout", "harvest", "rest"],
        &sequence(&[
            Effect::Draw {
                player: Players::You,
                count: Amount::Votes(1),
            },
            exile(top_of_library_amount(&Players::You, &Amount::Votes(2))),
        ]),
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Council's dilemma — When this permanent enters, starting with you, each player votes for \
         sprout, harvest, or rest. Draw a card for each harvest vote. Exile the top card of your \
         library for each rest vote."
    );
}

/// "That player" is the opponent who received the vote.
#[test]
fn a_secret_vote_for_players_says_what_each_vote_does() {
    static ABILITY: Ability = Ability::spell().effect(&Effect::secret_player_vote(
        &Effect::DealDamage {
            to: Recipients::Both(
                that_player(),
                permanents_controlled_by(&Players::ThatPlayer, creature()),
            ),
            amount: Amount::Fixed(2),
        },
        &draw(you(), 1),
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Secret council — Each player secretly votes for another player, then those votes are \
         revealed. For each vote an opponent received, this spell deals 2 damage to that \
         player and each creature that player controls. For each vote you received, draw a card."
    );
}

/// The stun counters follow the votes of each creature, and the vote names no targets.
#[test]
fn a_secret_vote_for_creatures_says_what_each_voted_creature_gets() {
    static ABILITY: Ability = Ability::spell().effect(&Effect::secret_vote_for_creatures(
        creature(),
        &Effect::ForEachObject {
            objects: those(),
            effect: &sequence(&[
                Effect::AddCounters {
                    objects: Objects::Each,
                    kind: CounterKind::Stun,
                    count: Amount::VotesReceived,
                },
                Effect::Tap(Objects::Each),
            ]),
        },
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Secret council — Each player secretly votes for a creature, then those votes are revealed. \
         For each creature with one or more votes, put that many stun counters on it, then tap it."
    );
}

#[test]
fn a_secret_choice_of_two_words_says_what_each_outcome_does() {
    static ABILITY: Ability = Ability::spell().effect(&Effect::secret_binary(
        ["stay", "go"],
        [
            &deal_damage_to(each_opponent(), 1),
            &deal_damage_to(each_opponent(), 2),
        ],
        &deal_damage_to(Players::WithNumber(NumberRank::ChoseFirst), 3),
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Each opponent secretly chooses stay or go, then the choices are revealed. If each \
         opponent chose stay, this spell deals 1 damage to each of them. If each opponent chose go, \
         this spell deals 2 damage to each of them. Otherwise, this spell deals 3 damage to each opponent \
         who chose stay."
    );
}

/// Each opponent answers for themselves, and is "that player" in what their answer does.
#[test]
fn a_choice_of_each_opponent_says_what_each_answer_does() {
    static ABILITY: Ability = Ability::spell().effect(&Effect::collect_options(
        each_opponent(),
        each_opponent(),
        &["wine", "cheese"],
        &[
            for_each_player(
                Players::WithNumber(NumberRank::Chose(0)),
                &draw(Players::YouAndThatPlayer, 1),
            ),
            lose_life(Players::WithNumber(NumberRank::Chose(1)), 2),
        ],
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Each opponent chooses wine or cheese. For each player who chose wine, you and that player \
         each draw a card. Each player who chose cheese loses 2 life."
    );
}

/// The controller answers for every player, and an answer is what that player is called.
#[test]
fn a_choice_for_each_player_names_them_by_the_answer() {
    static ABILITY: Ability = Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            draw(Players::WithNumber(NumberRank::Chose(0)), 1),
            lose_life(Players::WithNumber(NumberRank::Chose(1)), 2),
        ],
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "For each player, choose friend or foe. Each friend draws a card. Each foe loses 2 life."
    );
}

#[test]
fn a_secret_choice_of_permanents_is_revealed_and_then_used() {
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::secret_selections(
                you_and_target_player(),
                permanents_controlled_by(&target_player(), creature()),
            ),
            sacrifice(those()),
        ]));
    assert_eq!(
        render_ability(&ABILITY),
        "You and target opponent each secretly choose a creature that player controls. Then those \
         choices are revealed, and that player sacrifices those creatures."
    );
}

#[test]
fn a_secret_pair_of_creatures_is_revealed_and_then_destroyed() {
    static ABILITY: Ability = Ability::spell().effect(&sequence(&[
        Effect::secret_creature_pair(),
        destroy(those()),
    ]));
    assert_eq!(
        render_ability(&ABILITY),
        "Each player secretly chooses a creature they control and a creature they don't control. \
         Then those choices are revealed. Destroy each creature chosen this way."
    );
}

/// The amount is of tokens created, and the trigger of what the mana came from.
#[test]
fn treasures_created_and_spent_are_said() {
    static CREATED: Ability = Ability::activated(Cost::TAP)
        .where_x()
        .effect(&Effect::Draw {
            player: Players::You,
            count: Amount::Tally(
                Players::You,
                Tally::CreatedMatching(&Filter::Subtype(Subtype::Treasure)),
                Span::ThisTurn,
            ),
        });
    static PAID: Ability = Ability::triggered(
        &const { Trigger::pays_with_mana_from(Players::EachOpponent, Subtype::Treasure) },
    )
    .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&CREATED),
        "{T}: Draw X cards, where X is the number of Treasure tokens you created this turn."
    );
    assert_eq!(
        render_ability(&PAID),
        "Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was \
         spent to cast it or activate it, draw a card."
    );
}
