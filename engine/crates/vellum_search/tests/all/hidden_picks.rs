//! States redealt while a pile of cards is being chosen.

use crate::common::{agents, games, play, redeal};
use vellum_cards::{CARDS, names};
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::Pending;
use vellum_engine::{Format, GameTable, Profile, Scratch, State};

/// Sauron's Ransom has an opponent put cards face down in a pile, picks its caster does not
/// see. A state redealt from what either player knows while the pile is chosen holds up.
#[test]
fn a_face_down_pile_separated_by_an_opponent_can_be_redealt() {
    let deck: &[(u8, &str)] = &[
        (16, names::SAURONS_RANSOM),
        (12, names::ISLAND),
        (12, names::SWAMP),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut rng = SplitMix64::new(7);
    let mut reached = 0;
    for seed in 0..games(3) {
        let mut s = State::new(&t, seed, Profile::EXACT).unwrap();
        play(
            &t,
            &mut s,
            &mut Scratch::new(),
            &mut agents(seed),
            |s, d| {
                if matches!(s.pending(), Pending::Resolving(r) if r.hidden_picks().next().is_some())
                {
                    reached += 1;
                    redeal(s, d.decider, &t, &mut rng)
                        .check_invariants(&t)
                        .unwrap();
                }
            },
        );
    }
    assert!(reached > 0, "no pile was chosen");
}
