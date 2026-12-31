//! The rollout policy's order of the effects on damage where a player stands for one of them.

use vellum_cards::{CARDS, names};
use vellum_engine::card::Purpose;
use vellum_engine::{Opt, Scratch, Step, observe};
use vellum_scenario::prelude::{ME, Resolve, THEM};
use vellum_scenario::{Live, P0, Scenario};
use vellum_search::RolloutPolicy;

/// Lightning Bolt at a creature under Furnace of Rath, Acolyte's Reward and a copy of it that deals
/// its damage to the other player. The two shields prevent 4, so preventing first leaves nothing,
/// and doubling first kills the creature. The policy prevents first though no card is shown for
/// either shield.
#[test]
fn the_rollout_policy_applies_a_shield_shown_by_a_player_before_a_multiplier() {
    const ORDER: Scenario = Scenario::new("Furnace of Rath and a copied Acolyte's Reward")
        .battlefield(
            P0,
            &[
                names::FURNACE_OF_RATH,
                names::PRECINCT_CAPTAIN,
                names::HILL_GIANT,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .hand(
            P0,
            &[
                names::ACOLYTES_REWARD,
                names::TWINCAST,
                names::LIGHTNING_BOLT,
            ],
        );
    let mut live = Live::new(&CARDS, &ORDER).unwrap();
    for action in [
        ME.casts(names::ACOLYTES_REWARD),
        ME.targets(names::HILL_GIANT),
        ME.targets_player(THEM),
        ME.casts(names::TWINCAST),
        Resolve,
        ME.targets(names::HILL_GIANT),
        ME.targets_player(ME),
        Resolve,
        Resolve,
        ME.casts(names::LIGHTNING_BOLT),
        ME.targets(names::HILL_GIANT),
        Resolve,
    ] {
        live.act(action).unwrap();
    }
    let Step::Decide(d) = live.position(ME.picks(names::FURNACE_OF_RATH)).unwrap() else {
        panic!("the game ended");
    };
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::Replace, 3), "{d:?}");
    let t = live.table();
    let mut x = Scratch::new();
    let obs = observe(live.state(), t, &mut x, d.decider);
    let c = RolloutPolicy::new(t).choose(t, obs, &d);
    let chosen = d.candidates.option(c);
    assert!(matches!(chosen, Some(Opt::Player(_))), "{chosen:?}");
}
