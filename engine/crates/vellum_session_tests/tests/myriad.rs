//! What the controller of a creature with myriad sees in a game of three: the question about a
//! token names the opponent it would attack, and declining is its default answer.

use crate::common::english;
use crate::play::{Play, to_human};
use vellum_cards::names::{DARK_RITUAL, GRIZZLY_BEARS, MUDDLE_THE_EVER_CHANGING, SWAMP};
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{P0, P1, P2, Scenario, TurnStep};
use vellum_session::prompt::Purpose;
use vellum_session::protocol::{Candidate, CandidateIndex, Kind};

#[test]
fn the_question_names_the_opponent_the_token_would_attack() {
    const MUDDLE: Scenario = Scenario::new("Muddle attacks one of two opponents")
        .seats(3)
        .at(4, P0, TurnStep::PrecombatMain)
        .hand(P0, &[DARK_RITUAL])
        .battlefield(P0, &[MUDDLE_THE_EVER_CHANGING, SWAMP])
        .permanents(P0, &[Permanent::new(GRIZZLY_BEARS).tapped()])
        .library(P0, &[SWAMP; 6])
        .library(P1, &[SWAMP; 6])
        .library(P2, &[SWAMP; 6]);
    // Attack the first opponent and then the second: the question is about the other one.
    for (attacked, asked) in [(0, "Attacking Opponent 2"), (1, "Attacking Opponent 1")] {
        let mut play = Play::large(&MUDDLE);
        play.choose(|c| matches!(c, Candidate::Cast { .. }));
        while !play.decision().prompt.is(Purpose::May) {
            let decision = play.decision();
            let offers = |wanted: fn(&Candidate) -> bool| {
                (decision.candidates.iter()).any(|c| wanted(&c.option))
            };
            if decision.kind == Kind::Priority {
                play.choose(|c| *c == Candidate::Pass);
            } else if offers(|c| matches!(c, Candidate::Attack { .. })) {
                play.choose(|c| matches!(c, Candidate::Attack { .. }));
            } else if decision.kind == Kind::AttackTarget {
                // Both opponents are "attack an opponent", in turn order.
                let answer = (play.game)
                    .answer(decision.id, CandidateIndex(attacked))
                    .unwrap();
                play.game.choose(answer);
                play.view = to_human(&mut play.game);
            } else {
                // One target, and it is Grizzly Bears.
                let last = decision.candidates.last().unwrap().option.clone();
                play.choose(|c| *c == last);
            }
        }
        let prompt = &play.decision().prompt;
        assert_eq!(english(&prompt.title), "Create a token copy?");
        assert_eq!(english(&prompt.subtitle), asked);
        let put_forward: Vec<_> = (prompt.buttons.iter())
            .filter(|button| button.primary)
            .map(|button| english(&button.label))
            .collect();
        assert_eq!(put_forward, ["Decline"]);
    }
}
