//! Storm ([CR 702.40](https://yawgatog.com/resources/magic-rules/#R70240)).

use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const PRIOR_SPELLS: usize = 20;
const TENDRILS: &str = names::TENDRILS_OF_AGONY;
const CRYPT: &str = names::TORMODS_CRYPT;

const fn storm_hand() -> [&'static str; PRIOR_SPELLS + 1] {
    let mut hand = [CRYPT; PRIOR_SPELLS + 1];
    hand[PRIOR_SPELLS] = TENDRILS;
    hand
}

const fn storm_actions() -> [Action; 4 * PRIOR_SPELLS + 7] {
    let mut actions = [Resolve; 4 * PRIOR_SPELLS + 7];
    let cast = 2 * PRIOR_SPELLS;
    let first_copy_target = cast + 3;
    let full_stack = first_copy_target + PRIOR_SPELLS;
    let final_life = full_stack + PRIOR_SPELLS + 2;
    let mut i = 0;
    while i < PRIOR_SPELLS {
        actions[2 * i] = ME.casts(CRYPT);
        actions[first_copy_target + i] = ME.targets_player(THEM);
        i += 1;
    }
    actions[cast] = ME.casts(TENDRILS);
    actions[cast + 1] = ME.targets_player(THEM);
    actions[full_stack] = stack(21);
    actions[final_life] = ME.life(62);
    actions[final_life + 1] = THEM.life(18);
    actions
}

pub const STORM: &[Scenario] =
    &[
        Scenario::new("Storm asks for twenty targets and puts twenty copies on the stack")
            .interaction(&[CRYPT])
            .hand(P0, &storm_hand())
            .battlefield(P0, &[names::SWAMP; 4])
            .life(P1, 60)
            .actions(&storm_actions()),
    ];
