//! The rollout policy's choice among effects of one permanent that replace the same draw and are
//! told apart by their targets, as two activations of `Words of War` are.

use vellum_cards::{CARDS, names};
use vellum_engine::{Opt, Scratch, Step, observe};
use vellum_scenario::prelude::{ME, Resolve, THEM};
use vellum_scenario::{Live, P0, P1, Scenario};
use vellum_search::RolloutPolicy;

/// One activation aims at the player's own creature and the other at the opponent: the policy
/// damages the opponent, whichever was activated first.
#[test]
fn the_rollout_policy_spares_its_own_creature() {
    const BOTH: Scenario = Scenario::new("two activations of Words of War")
        .battlefield(
            P0,
            &[
                names::WORDS_OF_WAR,
                names::GRIZZLY_BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[names::ISLAND, names::ISLAND]);
    let mut live = Live::new(&CARDS, &BOTH).unwrap();
    for action in [
        ME.activates(names::WORDS_OF_WAR, 0),
        ME.targets(names::GRIZZLY_BEARS),
        Resolve,
        ME.activates(names::WORDS_OF_WAR, 0),
        ME.targets_player(THEM),
        Resolve,
        ME.casts(names::DIVINATION),
        Resolve,
    ] {
        live.act(action).unwrap();
    }
    let Step::Decide(d) = live.position(ME.picks(names::GRIZZLY_BEARS)).unwrap() else {
        panic!("the game ended");
    };
    assert_eq!(d.prompt.purpose, vellum_engine::card::Purpose::Replace);
    let t = live.table();
    let mut x = Scratch::new();
    let obs = observe(live.state(), t, &mut x, d.decider);
    let c = RolloutPolicy::new(t).choose(t, obs, &d);
    assert_eq!(d.candidates.option(c), Some(Opt::Player(P1)));
}
