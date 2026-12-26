//! The creature types of a source that has left the battlefield before its ability resolves
//! ([CR 608.2h]): the ability uses the object's last known information. Neither `XMage` nor Forge
//! offers Tajuru Paragon's pick once it has left, so no oracle can play this.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::{Castings, FaceIx};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM};

use crate::{CARDS, names};

const PARAGON: &str = names::TAJURU_PARAGON;
const PACKBEAST: &str = names::STONEWORK_PACKBEAST;
const CHARM: &str = names::MISERY_CHARM;

#[test]
fn a_destroyed_tajuru_paragon_still_shares_its_creature_types() {
    const DESTROYED: Scenario = Scenario::new("the Paragon leaves with its trigger waiting")
        .battlefield(P0, &[names::FOREST; 5])
        .battlefield(P1, &[names::SWAMP])
        .hand(P0, &[PARAGON])
        .hand(P1, &[CHARM])
        .library(
            P0,
            &[
                PACKBEAST,
                names::LLANOWAR_ELVES,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            Action::Cast {
                player: P0,
                card: PARAGON,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.passes(),
            THEM.casts(CHARM),
            THEM.chooses_form(0),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(PACKBEAST),
            ME.has(Zone::Hand, PACKBEAST, 1),
        ]);
    vellum_scenario::run(&CARDS, &DESTROYED).unwrap_or_else(|e| panic!("{e}"));
}
