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
