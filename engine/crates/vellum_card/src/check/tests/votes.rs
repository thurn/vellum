//! What the definition check says of votes ([`ChoiceEffect::Vote`]) and of the amounts that read
//! them ([`Amount::Votes`]).

use super::checked;
use crate::Malformed;
use crate::prelude::*;

const fn gains(option: u8) -> Effect {
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Votes(option),
    }
}

static WORDS: &[&str] = &["one", "other"];
static ONE: Effect = gains(0);
static OTHER: Effect = gains(1);
static THIRD: Effect = gains(2);
static VOTE: Effect = Effect::vote(WORDS, &sequence(&[ONE, OTHER]));

static VOTED: [Ability; 1] = [Ability::spell().effect(&VOTE)];
static NO_SUCH_OPTION: [Ability; 1] = [Ability::spell().effect(&Effect::vote(WORDS, &THIRD))];
static NO_VOTE: [Ability; 1] = [Ability::spell().effect(&ONE)];
static AFTER_THE_VOTE: [Ability; 1] =
    [Ability::spell().effect(&sequence(&[Effect::vote(WORDS, &ONE), OTHER]))];

#[test]
fn only_what_a_vote_does_reads_the_votes_for_its_options() {
    assert_eq!(checked(&VOTED), Ok(()));
    assert!(checked(&NO_SUCH_OPTION).is_err());
    assert!(checked(&NO_VOTE).is_err());
    assert!(checked(&AFTER_THE_VOTE).is_err());
}

static ONE_WORD: [Ability; 1] = [Ability::spell().effect(&Effect::vote(&["one"], &ONE))];
static FIVE_WORDS: [Ability; 1] =
    [Ability::spell().effect(&Effect::vote(&["a", "b", "c", "d", "e"], &ONE))];
static TWO_VOTES: [Ability; 1] = [Ability::spell().effect(&sequence(&[VOTE, VOTE]))];

#[test]
fn an_ability_has_one_vote_among_two_to_four_options() {
    assert!(checked(&ONE_WORD).is_err());
    assert!(checked(&FIVE_WORDS).is_err());
    assert!(checked(&TWO_VOTES).is_err());
}

/// The votes a player received are read for one player at a time after a vote for players, and those a
/// creature received for one creature at a time after a vote for creatures.
#[test]
fn only_a_vote_for_players_or_creatures_counts_what_each_received() {
    static EACH: Effect = Effect::ForEachPlayer {
        players: Players::EachPlayer,
        starting_with_you: false,
        effect: &Effect::GainLife {
            player: Players::ThatPlayer,
            amount: Amount::VotesReceived,
        },
    };
    static ALONE: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::VotesReceived,
    };
    static UNVOTED: Effect = draw(Players::WithNumber(crate::NumberRank::NoVotes), 1);
    static STUNS: Effect = Effect::ForEachObject {
        objects: Objects::Those,
        effect: &Effect::AddCounters {
            objects: Objects::Each,
            kind: CounterKind::Stun,
            count: Amount::VotesReceived,
        },
    };
    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    let with = |effect: Effect| {
        let effect: &'static Effect = Box::leak(Box::new(effect));
        checked(Box::leak(Box::new([Ability::spell().effect(effect)])))
    };
    assert_eq!(with(Effect::secret_vote_for_players(&EACH)), Ok(()));
    assert_eq!(with(Effect::secret_vote_for_players(&UNVOTED)), Ok(()));
    assert_eq!(
        with(Effect::secret_vote_for_creatures(CREATURE, &STUNS)),
        Ok(())
    );
    assert!(with(Effect::secret_vote_for_players(&ALONE)).is_err());
    assert!(with(Effect::secret_vote_for_creatures(CREATURE, &EACH)).is_err());
    assert!(with(Effect::secret_vote_for_creatures(CREATURE, &UNVOTED)).is_err());
    assert!(with(EACH).is_err());
    assert!(with(UNVOTED).is_err());
}

/// "Each opponent who voted for a choice you voted for" is read from the ballot that an ability on
/// "whenever players finish voting" triggered on, so no other ability names those players, alone or
/// beside you. That trigger is about every voter, so it has no one "that player".
#[test]
fn only_the_end_of_a_vote_names_the_players_who_voted_with_you() {
    const FINISHED: crate::Trigger = crate::Trigger::voting_finished();
    const UPKEEP: crate::Trigger =
        crate::Trigger::step(crate::TurnStep::Upkeep, Players::EachPlayer);
    static ALIKE: Effect = draw(Players::VotingWithYou(true), 1);
    static WITH_YOU: Effect = draw(Players::YouAnd(&Players::VotingWithYou(false)), 1);
    static THAT_PLAYER: Effect = draw(Players::ThatPlayer, 1);
    let with = |trigger: &'static crate::Trigger, effect: &'static Effect| {
        checked(Box::leak(Box::new([
            Ability::triggered(trigger).effect(effect)
        ])))
    };
    for effect in [&ALIKE, &WITH_YOU] {
        assert_eq!(with(&FINISHED, effect), Ok(()));
        assert!(matches!(with(&UPKEEP, effect), Err(Malformed::NotYet(_))));
    }
    assert_eq!(with(&FINISHED, &THAT_PLAYER), Err(Malformed::ThatPlayer));
}

/// "For each vote" is of an option of the vote it is part of.
#[test]
fn for_each_vote_names_an_option_of_its_own_vote() {
    static FIRST: Effect = Effect::for_each_vote(1, &ONE);
    static MISSING: Effect = Effect::for_each_vote(2, &ONE);
    static WITHIN: [Ability; 1] = [Ability::spell().effect(&Effect::vote(WORDS, &FIRST))];
    static NO_OPTION: [Ability; 1] = [Ability::spell().effect(&Effect::vote(WORDS, &MISSING))];
    static NO_VOTE: [Ability; 1] = [Ability::spell().effect(&FIRST)];
    assert_eq!(checked(&WITHIN), Ok(()));
    assert!(matches!(checked(&NO_OPTION), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(&NO_VOTE), Err(Malformed::NotYet(_))));
}
