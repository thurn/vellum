//! The champion's decisions when a pile can win on its next turn.

use super::*;
use vellum_search::ProverStats;

/// Seat 0 with Underground Sea, Underground Sea and Swamp, holding Dark Ritual,
/// Doomsday, and Brainstorm, so the prover builds a pile this turn and cracks it with
/// Brainstorm next turn. Seat 1 controls two Islands and `creatures`, and holds two Islands,
/// shown to seat 0 so every world the plan check deals holds them.
fn pile_against_creatures(creatures: &'static [&'static str]) -> Scenario {
    const LANDS: [&str; 3] = [UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP];
    const HAND: [&str; 3] = [DARK_RITUAL, DOOMSDAY, BRAINSTORM];
    let mut owned = LANDS.to_vec();
    owned.extend(HAND);
    let mut theirs = vec![ISLAND, ISLAND];
    theirs.extend(creatures);
    Scenario::new("Doomsday for next turn against creatures")
        .battlefield(P0, &LANDS)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .battlefield(P1, theirs.leak())
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// The champion's first play with seat 1's hand revealed in every sampled world.
fn first_play(scenario: &Scenario) -> (Opt<Small>, ProverStats) {
    use vellum_engine::event::Sink;
    use vellum_engine::{Slot, Zone, ZoneKey};
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let held = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| held.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    let mut x = Scratch::new();
    let Step::Decide(d): Step<Small> = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(d.decider, P0);
    let settings = Settings {
        family: Family {
            options: Options {
                prove: true,
                goals: true,
                ..DEEP_SEARCHER.options
            },
            ..DEEP_SEARCHER
        },
        // Enough for the prover's sixteenth and the plan check's replays in sixteen worlds.
        work: 200_000,
        threads: 1,
        miniature: None,
    };
    let mut agent = LongSearch::new(&t, settings, 3);
    let choice = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    (d.candidates.option(choice).unwrap(), agent.prover_stats())
}

fn adopts_plan(scenario: &Scenario) -> bool {
    first_play(scenario).1.adopted != 0
}

/// The prover answers every opponent decision with a pass, so it proves a pile built this turn
/// and cracked next turn even when the opponent's creatures will attack in between. Doomsday
/// halves seat 0's life from 20 to 10, and two Craw Wurms deal 12 before its turn comes: the
/// plan check plays the opponent's attack and drops the plan. Against Grizzly Bears, whose 2
/// damage leaves it at 8, the plan survives the attack and is adopted.
#[test]
fn the_plan_check_drops_a_pile_the_opponents_attack_kills() {
    assert!(
        adopts_plan(&pile_against_creatures(&[GRIZZLY_BEARS])),
        "dropped a plan that survives the attack, so the test shows nothing"
    );
    assert!(
        !adopts_plan(&pile_against_creatures(&[CRAW_WURM, CRAW_WURM])),
        "adopted a plan whose caster dies to the attack before it wins"
    );
}

/// Winning next turn requires drawing the Oracle and casting it with both blue sources.
/// The other cards in the pile cannot replace a destroyed Underground Sea.
fn two_blue_sources() -> Scenario {
    Scenario::new("Doomsday with just enough blue mana for the Oracle")
        .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
        .hand(P0, &[DOOMSDAY])
        .library(
            P0,
            &[
                STREET_WRAITH,
                STREET_WRAITH,
                STREET_WRAITH,
                THASSAS_ORACLE,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// The prover finds a win against passes. Once the plan check rejects it,
/// the search must not cast the same spell on its own and lose to decking.
#[test]
fn the_search_holds_doomsday_without_a_surviving_plan() {
    let scenario = two_blue_sources().battlefield(P1, &[ISLAND, ISLAND, WASTELAND]);
    let (play, stats) = first_play(&scenario);
    assert_eq!(stats.proofs, 1);
    assert_eq!(stats.adopted, 0);
    assert_eq!(play, Opt::Pass);
}

/// Wasteland in hand cannot answer Doomsday on the stack, but the opponent
/// can play it and destroy a source before the caster untaps.
#[test]
fn the_plan_check_tries_a_land_and_its_activation() {
    let scenario = two_blue_sources();
    let (play, stats) = first_play(&scenario.hand(P1, &[ISLAND]));
    assert_eq!(stats.adopted, 1);
    assert!(matches!(play, Opt::Cast { .. }));
    let (play, stats) = first_play(&scenario.hand(P1, &[WASTELAND]));
    assert_eq!(stats.proofs, 1);
    assert!(stats.worlds >= 8);
    assert_eq!(stats.adopted, 0);
    assert_eq!(play, Opt::Pass);
}
