//! The rollout policy and "You may play lands and cast spells from among cards exiled this way",
//! as Gix, Yawgmoth Praetor says: the policy plays the land it is offered for nothing.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, DecisionKind, Opt, Profile, Replay, Scratch, Step, apply, next, observe,
};
use vellum_scenario::{P0, P1, Scenario, position};
use vellum_search::RolloutPolicy;

/// Gix, and the lands that pay for its ability.
static BOARD: [&str; 8] = {
    let mut board = [names::SWAMP; 8];
    board[0] = names::GIX_YAWGMOTH_PRAETOR;
    board
};

/// Whether the policy plays the land when Gix's ability offers one, with `hand` in P0's hand to
/// discard.
fn plays_the_land(hand: &'static [&'static str]) -> bool {
    let scenario = Scenario::new("Gix exiles a land")
        .battlefield(P0, &BOARD)
        .hand(P0, hand)
        .library(P1, &[names::FOREST, names::FOREST]);
    let (t, mut s) = position(&CARDS, &scenario).unwrap();
    s.set_profile(Profile::SMART);
    let policy = RolloutPolicy::new(&t);
    let mut x = Scratch::new();
    for _ in 0..50 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::CastOffer {
            let choice = policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d);
            return matches!(d.candidates.option(choice), Some(Opt::PlayLand(_)));
        }
        // Activate Gix's ability with X as large as it can be, then play on.
        let choice = (0..d.len())
            .map(Choice::at)
            .rfind(|&c| {
                matches!(
                    d.candidates.option(c),
                    Some(Opt::Activate { slot, .. })
                        if s.definition_name(&t, slot) == names::GIX_YAWGMOTH_PRAETOR
                ) || d.kind == DecisionKind::X
            })
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    panic!("no offer came");
}

#[test]
fn a_rollout_plays_a_land_offered_as_an_ability_resolves() {
    assert!(plays_the_land(&[names::MOUNTAIN]));
    // A card with Phyrexian mana has the policy score the offer by its rules for special costs.
    assert!(plays_the_land(&[names::DISMEMBER]));
}
