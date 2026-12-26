//! What a trace says about a cast offer, for the oracles that replay it.

use vellum_cards::{CARDS, names};
use vellum_engine::DecisionKind;
use vellum_scenario::prelude::{ME, Resolve, THEM};
use vellum_scenario::{Action, FaceIx, Pick, Scenario, trace};

const HOLE: Action = Action::answer(
    vellum_engine::Seat::P0,
    DecisionKind::CastOffer,
    Pick::Cast {
        card: names::PORTABLE_HOLE,
        face: FaceIx::FRONT,
        costs: vellum_engine::card::Castings::NONE,
    },
);

#[test]
fn a_cast_offer_of_two_owners_cards_of_one_name_says_whose_was_taken() {
    let scenario = const {
        &Scenario::new("Etali takes one of two Portable Holes")
            .hand(ME.seat(), &[names::ETALI_PRIMAL_CONQUEROR])
            .battlefield(ME.seat(), &["Mountain"; 7])
            .library(ME.seat(), &[names::PORTABLE_HOLE])
            .library(THEM.seat(), &[names::PORTABLE_HOLE])
            .actions(&[
                ME.casts(names::ETALI_PRIMAL_CONQUEROR),
                Resolve,
                Resolve,
                HOLE,
                HOLE,
            ])
    };
    let positions = trace(&CARDS, scenario).unwrap_or_else(|failure| panic!("{failure}"));
    let owners: Vec<_> = (positions.iter())
        .filter(|p| p.kind == Some(DecisionKind::CastOffer))
        .map(|p| p.cast_owner)
        .collect();
    // With one Portable Hole left, its name says which.
    assert_eq!(owners, [Some(ME.seat()), None]);
}
