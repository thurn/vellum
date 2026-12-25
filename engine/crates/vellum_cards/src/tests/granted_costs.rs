//! A game holds two cards that each give spells a cost no keyword names, and each cost is paid
//! on its own.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind::Energy;
use vellum_scenario::{Action, P0, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve};

use crate::{CARDS, names};

/// Primal Prayers' "{E}" and Leyline of Mutation's "{W}{U}{B}{R}{G}" are told apart by the
/// numbers the game gives them, whichever has which.
#[test]
fn primal_prayers_and_leyline_of_mutation_share_a_game() {
    const LANDS: [&str; 5] = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
    ];
    let plays = |for_energy: u8, for_colors: u8| {
        let casts = |card, number| Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_keyed(number),
        };
        let mut actions = vec![
            casts(names::GRIZZLY_BEARS, for_energy),
            Resolve,
            ME.controls(names::GRIZZLY_BEARS, 1),
            ME.player_counters(Energy, 0),
        ];
        actions.extend(LANDS.map(|land| ME.tapped(land, 0)));
        actions.extend([
            casts(names::SHIVAN_DRAGON, for_colors),
            Resolve,
            ME.controls(names::SHIVAN_DRAGON, 1),
        ]);
        actions.extend(LANDS.map(|land| ME.tapped(land, 1)));
        let scenario = Scenario::new("a spell for {E} and another for one mana of each color")
            .battlefield(
                P0,
                &[
                    names::PRIMAL_PRAYERS,
                    names::LEYLINE_OF_MUTATION,
                    names::PLAINS,
                    names::ISLAND,
                    names::SWAMP,
                    names::MOUNTAIN,
                    names::FOREST,
                ],
            )
            .player_counters(
                P0,
                &[Counters {
                    kind: Energy,
                    count: 1,
                }],
            )
            .hand(P0, &[names::GRIZZLY_BEARS, names::SHIVAN_DRAGON])
            .actions(Vec::leak(actions));
        vellum_scenario::plays_alike_in_both_layouts(&CARDS, &scenario)
    };
    let (one, other) = (plays(2, 0), plays(0, 2));
    assert!(one.is_ok() != other.is_ok(), "{one:?}, {other:?}");
}
