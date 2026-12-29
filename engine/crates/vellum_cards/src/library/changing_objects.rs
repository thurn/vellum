//! What an effect can see when a permanent leaves the game.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names::{BLADE_OF_THE_SIXTH_PRIDE, COLOSSAL_WHALE, MOUNTAIN, PILLAR_OF_FLAME, PLAINS};

const WHALE: Scenario = Scenario::new("Colossal Whale's owner loses")
    .seats(3)
    .life(P0, 1)
    .battlefield(P0, &[COLOSSAL_WHALE, PLAINS])
    .battlefield(P1, &[BLADE_OF_THE_SIXTH_PRIDE])
    .battlefield(P2, &[MOUNTAIN])
    .hand(P2, &[PILLAR_OF_FLAME])
    .library(P1, &[PLAINS; 3])
    .library(P2, &[MOUNTAIN; 3]);

const COLOSSAL_WHALE_TEST: &[Scenario] = &[WHALE
    .titled("A phased-in Whale returns its prey when its owner loses")
    .interaction(&[BLADE_OF_THE_SIXTH_PRIDE, PILLAR_OF_FLAME])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(COLOSSAL_WHALE),
        ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Resolve,
        ME.yes(),
        advance_to(3, TurnStep::PrecombatMain),
        ME.controls(COLOSSAL_WHALE, 1),
        THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
        Player(P2).casts(PILLAR_OF_FLAME),
        Player(P2).targets_player(ME),
        Resolve,
        THEM.controls(BLADE_OF_THE_SIXTH_PRIDE, 1),
        THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 0),
    ])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(COLOSSAL_WHALE, COLOSSAL_WHALE_TEST)];

// Both reference engines return the creature even though the effect cannot see
// the phased-out source leave (CR 702.26b, 702.26k). XMage's GameImpl.leave sends
// a zone change for every owned permanent. Forge's GameAction.ceaseToExist runs
// leave-play commands for every object whose zone was the battlefield.
#[test]
fn phased_out_whale_leaves_its_prey_in_exile() {
    use crate::names::GALADRIELS_DISMISSAL;

    const PHASED_OUT: Scenario = WHALE
        .titled("A phased-out Whale leaves its prey in exile when its owner loses")
        .interaction(&[
            BLADE_OF_THE_SIXTH_PRIDE,
            GALADRIELS_DISMISSAL,
            PILLAR_OF_FLAME,
        ])
        .hand(P0, &[GALADRIELS_DISMISSAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLOSSAL_WHALE),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
            ME.casts(GALADRIELS_DISMISSAL),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(COLOSSAL_WHALE, 0),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
            Player(P2).casts(PILLAR_OF_FLAME),
            Player(P2).targets_player(ME),
            Resolve,
            THEM.controls(BLADE_OF_THE_SIXTH_PRIDE, 0),
            THEM.has(Zone::Exile, BLADE_OF_THE_SIXTH_PRIDE, 1),
        ]);
    vellum_scenario::plays_alike_in_both_layouts(&crate::CARDS, &PHASED_OUT).unwrap();
}
