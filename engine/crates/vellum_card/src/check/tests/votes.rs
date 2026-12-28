//! What the definition check says of votes ([`ChoiceEffect::Vote`]) and of the amounts that read
//! them ([`Amount::Votes`]).

use super::checked;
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
