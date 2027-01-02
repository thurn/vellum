//! "Target player draws 2ˣ cards" where the count is more than the `Small` layout can hold. The
//! resolution runs out of capacity there, and a session makes the same call again in `Large`. A
//! count that wrapped round to 0 instead would let a player with an empty library survive.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, GameTable, Layout, Outcome, Replay, Scratch, StallReason, State, Step, apply, next,
};
use vellum_scenario::prelude::{ME, Permanent, THEM};
use vellum_scenario::{Live, P0, P1, Scenario};

const LIBRARY: &[&str] = &[names::ISLAND; 5];

/// How the game of `s` ends where each player takes the first choice, which is to pass.
fn ending<L: Layout>(mut s: State<L>, t: &GameTable) -> Outcome {
    let mut scratch = Scratch::new();
    for _ in 0..20 {
        match next(&mut s, t, &mut scratch, &mut Replay) {
            Step::Decide(_) => apply(&mut s, t, &mut scratch, &mut Replay, Choice(0)),
            Step::Over(outcome) => return outcome,
        }
    }
    panic!("the game went on");
}

/// P0 casts Mathemagics with an X of 8, for 256 cards, targeting `target`. Asserts that `Small`
/// has no room for the count, and returns how the game ends in `Large`.
fn draws_256(scenario: &Scenario, target: vellum_scenario::prelude::Player) -> Outcome {
    let mut live = Live::new(&CARDS, scenario).unwrap();
    live.act(ME.casts(names::MATHEMAGICS)).unwrap();
    live.act(ME.x(8)).unwrap();
    live.act(ME.targets_player(target)).unwrap();
    assert_eq!(
        ending(*live.state(), live.table()),
        Outcome::Stalled(StallReason::Capacity)
    );
    ending(live.state().widen(), live.table())
}

#[test]
fn a_player_told_to_draw_256_cards_draws_from_an_empty_library() {
    let scenario = Scenario::new("Mathemagics for 256")
        .battlefield(P0, &[names::ISLAND; 18])
        .hand(P0, &[names::MATHEMAGICS])
        .library(P1, LIBRARY);
    assert_eq!(draws_256(&scenario, THEM), Outcome::Win(P0));
}

/// Teferi's Ageless Insight replaces each of the 256 draws with two.
#[test]
fn replaced_draws_find_the_library_empty_too() {
    let scenario = Scenario::new("Mathemagics for 256 with each draw replaced")
        .permanents(
            P0,
            const { &[Permanent::new(names::TEFERIS_AGELESS_INSIGHT)] },
        )
        .battlefield(P0, &[names::ISLAND; 18])
        .hand(P0, &[names::MATHEMAGICS])
        .library(P0, LIBRARY);
    assert_eq!(draws_256(&scenario, ME), Outcome::Win(P1));
}

/// With X = 19 (524,288 draws) and Teferi's Ageless Insight replacing each draw, the resolution
/// must stop once the library is empty and the player has already attempted to draw from it.
#[test]
fn replaced_draws_of_a_huge_count_stop_at_an_empty_library() {
    let scenario = Scenario::new("Mathemagics for 2^19 with each draw replaced")
        .permanents(
            P0,
            const { &[Permanent::new(names::TEFERIS_AGELESS_INSIGHT)] },
        )
        .battlefield(P0, &[names::ISLAND; 40])
        .hand(P0, &[names::MATHEMAGICS])
        .library(P0, LIBRARY);
    let mut live = Live::new(&CARDS, &scenario).unwrap();
    live.act(ME.casts(names::MATHEMAGICS)).unwrap();
    live.act(ME.x(19)).unwrap();
    live.act(ME.targets_player(ME)).unwrap();
    assert_eq!(
        ending(*live.state(), live.table()),
        Outcome::Stalled(StallReason::Capacity)
    );
    assert_eq!(ending(live.state().widen(), live.table()), Outcome::Win(P1));
}
