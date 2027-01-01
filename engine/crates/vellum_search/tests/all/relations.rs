//! Replay generated scenarios with changes that should leave the public position alone.

use vellum_cards::{CARDS, generate, names};
use vellum_engine::card::{Bring, Effect, KeywordEffect};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Large, LargeCardIx, Seat, Zone};
use vellum_scenario::{Action, Assertion, Ending, P0, P1, Pick, Scenario};

use crate::common::{first_seed, games};

#[derive(Clone, Copy, Debug)]
enum Relation {
    Seats,
    UnusedRules,
    HandOrder,
}

#[test]
fn swapping_seats_preserves_the_outcome() {
    compare_generated(Relation::Seats);
}

#[test]
fn swapping_seats_preserves_the_payment_decision() {
    use vellum_scenario::prelude::*;

    const SCENARIO: Scenario = Scenario::new("pay with mana left by Orzhov Basilica")
        .seed(34_126_084_181_873)
        .at(3, P0, vellum_engine::TurnStep::PrecombatMain)
        .hand(P0, &[names::CHANNEL_HARM, names::CAPASHEN_STANDARD])
        .battlefield(
            P0,
            &[
                names::SNOW_COVERED_SWAMP,
                names::NIVIX_AERIE_OF_THE_FIREMIND,
                names::ORZHOV_BASILICA,
                names::ISLAND,
                names::FIERY_ISLET,
                names::WOODED_RIDGELINE,
                names::SPECTRAL_GATEGUARDS,
            ],
        )
        .library(P0, &[names::ISLAND; 8])
        .library(P1, &[names::ISLAND; 8])
        .actions(&[
            ME.casts(names::CAPASHEN_STANDARD),
            Resolve,
            ME.activates(names::CAPASHEN_STANDARD, 2),
            Resolve,
        ]);
    assert!(compare(Relation::Seats, &SCENARIO).unwrap());
}

#[test]
fn automatic_payment_taps_lands_before_mana_creatures_in_either_seat() {
    use vellum_scenario::prelude::*;

    // Both creatures sort before the lands by name, the order of otherwise equal sources.
    const SCENARIO: Scenario = Scenario::new("pay a generic cost beside mana creatures")
        .at(3, P0, vellum_engine::TurnStep::PrecombatMain)
        .hand(P0, &[names::CURSED_TOTEM])
        .battlefield(
            P0,
            &[
                names::GOLD_MYR,
                names::LLANOWAR_ELVES,
                names::ISLAND,
                names::PLAINS,
            ],
        )
        .library(P0, &[names::ISLAND; 8])
        .library(P1, &[names::ISLAND; 8])
        .actions(&[
            ME.casts(names::CURSED_TOTEM),
            Resolve,
            ME.tapped(names::GOLD_MYR, 0),
            ME.tapped(names::LLANOWAR_ELVES, 0),
        ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
    assert!(compare(Relation::Seats, &SCENARIO).unwrap());
}

#[test]
fn enabling_unused_rules_preserves_the_outcome() {
    compare_generated(Relation::UnusedRules);
}

#[test]
fn reversing_each_hand_preserves_the_outcome() {
    compare_generated(Relation::HandOrder);
}

#[test]
fn skips_a_script_that_discards_at_random() {
    use vellum_scenario::prelude::*;

    const SCENARIO: Scenario = Scenario::new("random discard before the snapshot")
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[names::HYMN_TO_TOURACH])
        .hand(P1, &[names::PLAINS, names::ISLAND, names::MOUNTAIN])
        .actions(&[
            ME.casts(names::HYMN_TO_TOURACH),
            ME.targets_player(THEM),
            Resolve,
        ]);
    let facts = vellum_scenario::outcome_if_deterministic(&CARDS, &SCENARIO).unwrap();
    assert_eq!(facts, None);
}

#[test]
fn skips_adding_to_a_sideboard_a_card_can_read() {
    let scenario =
        Scenario::new("a card can read the sideboard").hand(P1, &[names::GLITTERING_WISH]);
    assert!(change(Relation::UnusedRules, &scenario).unwrap().is_none());
}

fn compare_generated(relation: Relation) {
    let count = usize::try_from(games(50)).expect("the seed count fits in usize");
    let first = first_seed();
    let mut compared = 0;
    for (seed, scenario) in generate::seeded(first).take(count) {
        let Some(scenario) = scenario else { continue };
        if compare(relation, &scenario).unwrap_or_else(|fact| {
            panic!("first failure fuzz::relations::{relation:?}, seed {seed}: {fact}");
        }) {
            compared += 1;
        }
    }
    println!("{relation:?}: compared {compared} of {count} seeds starting at {first}");
    // A relation that skips all scenarios cannot pass. Keep the coverage floor at 20
    // comparisons per 50 seeds, with at least one for a single-seed reproduction.
    let minimum = (count * 2).div_ceil(5).max(1);
    assert!(
        compared >= minimum,
        "{relation:?}, starting seed {first}: compared {compared} of {count}, need {minimum}"
    );
}

fn compare(relation: Relation, scenario: &Scenario) -> Result<bool, String> {
    let Some(changed) = change(relation, scenario)? else {
        return Ok(false);
    };
    // A scenario starts in Small and never widens, as a session does when a list fills (§12.3),
    // so a game that runs out of room there has no outcome to compare.
    let play = |scenario| match vellum_scenario::outcome_if_deterministic(&CARDS, scenario) {
        // The script meets the stall at its end, or at the first action after it.
        Err(failure)
            if failure.message == "game stalled: Capacity"
                || failure
                    .message
                    .ends_with("the game is over (Stalled(Capacity))") =>
        {
            Ok(None)
        }
        played => played,
    };
    let Some(expected) = play(scenario).map_err(|failure| format!("original {failure}"))? else {
        return Ok(false);
    };
    let Some(mut actual) = play(&changed).map_err(|failure| format!("changed {failure}"))? else {
        return Ok(false);
    };
    if matches!(relation, Relation::Seats) {
        actual.iter_mut().for_each(swap_fact);
    }
    compare_facts(expected, actual)?;
    Ok(true)
}

/// Snapshot rows can be emitted in seat or zone-entry order. Match each occurrence once;
/// stack depths and the identities of otherwise identical permanents are part of the rows.
fn compare_facts(expected: Vec<Assertion>, mut actual: Vec<Assertion>) -> Result<(), String> {
    for fact in expected {
        let Some(index) = actual.iter().position(|&row| row == fact) else {
            return Err(format!("first missing public fact: {fact:?}"));
        };
        actual.remove(index);
    }
    if let Some(fact) = actual.first() {
        return Err(format!("first unexpected public fact: {fact:?}"));
    }
    Ok(())
}

fn change(relation: Relation, scenario: &Scenario) -> Result<Option<Scenario>, String> {
    let mut changed = *scenario;
    match relation {
        Relation::Seats => swap_seats(&mut changed),
        Relation::UnusedRules => return add_sideboard_card(changed),
        Relation::HandOrder => {
            if !changed
                .setup
                .players()
                .iter()
                .any(|p| p.hand.iter().ne(p.hand.iter().rev()))
            {
                return Ok(None);
            }
            for player in &mut changed.setup.players[..usize::from(changed.setup.seats)] {
                player.hand = Vec::leak(player.hand.iter().rev().copied().collect());
            }
        }
    }
    Ok(Some(changed))
}

fn add_sideboard_card(mut scenario: Scenario) -> Result<Option<Scenario>, String> {
    let original = table(&scenario)?;
    if reads_outside(&original) || original.can(Capability::ReadsEntriesSinceTurn) {
        return Ok(None);
    }
    // Premature Burial enables tracking when permanents entered. From the sideboard it
    // cannot put that history to use.
    let player = &mut scenario.setup.players[P0.index()];
    let mut sideboard = player.sideboard.to_vec();
    sideboard.push(names::PREMATURE_BURIAL);
    player.sideboard = Vec::leak(sideboard);
    if !table(&scenario)?.can(Capability::ReadsEntriesSinceTurn) {
        return Err(format!(
            "{} did not enable ReadsEntriesSinceTurn",
            names::PREMATURE_BURIAL
        ));
    }
    Ok(Some(scenario))
}

fn table(scenario: &Scenario) -> Result<GameTable, String> {
    vellum_scenario::position_in::<Large>(&CARDS, scenario)
        .map(|(table, _)| table)
        .map_err(|failure| failure.to_string())
}

/// The table includes both faces, tokens and other definitions brought in by the starting cards.
/// Read the rules vocabulary so a new wish or learn card needs no name added to this test.
fn reads_outside(table: &GameTable) -> bool {
    table.indices::<LargeCardIx>().any(|card| {
        table.def(card).faces.iter().any(|face| {
            face.abilities.iter().chain(face.grants).any(|ability| {
                ability.plays_from_outside()
                    || ability.self_cast_zone() == Some(Zone::Outside)
                    || ability.self_play_zone() == Some(Zone::Outside)
                    || ability.data_effects().any(|effect| {
                        effect.any(&|instruction| {
                            matches!(
                                instruction,
                                Effect::Wish { .. }
                                    | Effect::Bring(
                                        Bring::SearchZonesOrOutside { .. }
                                            | Bring::WishOrExile { .. }
                                            | Bring::WishTwoDifferentOpponentChooses
                                            | Bring::SearchOutsideSplit { .. }
                                            | Bring::PlayFromOutsideThisTurn
                                            | Bring::CastAnyNumberFromOutsideFree { .. }
                                    )
                                    | Effect::Keyword(
                                        KeywordEffect::Learn(_)
                                            | KeywordEffect::WishUnrevealed { .. }
                                            | KeywordEffect::PutFromOutsideUnrevealed { .. }
                                    )
                            )
                        })
                    })
            })
        })
    })
}

fn other_seat(seat: Seat) -> Seat {
    match seat {
        P0 => P1,
        P1 => P0,
        _ => panic!("expected one of two seats, got {seat:?}"),
    }
}

fn swap_seats(scenario: &mut Scenario) {
    assert_eq!(scenario.setup.seats, 2);
    scenario.setup.active = other_seat(scenario.setup.active);
    scenario.setup.players.swap(0, 1);
    for player in &mut scenario.setup.players[..2] {
        player.commander_damage.swap(0, 1);
    }
    let mut actions = scenario.actions.to_vec();
    for action in &mut actions {
        match action {
            Action::PlayLand { player, .. }
            | Action::Cast { player, .. }
            | Action::Activate { player, .. }
            | Action::TurnFaceUp { player, .. }
            | Action::Unlock { player, .. }
            | Action::Companion { player }
            | Action::PlotTop { player, .. }
            | Action::CancelDelayed { player, .. }
            | Action::EndEffect { player, .. }
            | Action::PayLifeForMana { player, .. }
            | Action::Concede { player } => *player = other_seat(*player),
            Action::Answer { player, pick, .. } => {
                *player = other_seat(*player);
                if let Pick::Player { player } = pick {
                    *player = other_seat(*player);
                }
            }
            Action::Resolve | Action::AdvanceTo { .. } => {}
            Action::Assert { assertion } => swap_fact(assertion),
        }
    }
    scenario.actions = Vec::leak(actions);
}

fn swap_fact(fact: &mut Assertion) {
    match fact {
        Assertion::Life { player, .. }
        | Assertion::RingLevel { player, .. }
        | Assertion::RingBearer { player, .. }
        | Assertion::Speed { player, .. }
        | Assertion::TeamWon { player }
        | Assertion::Designation { player, .. }
        | Assertion::Count { player, .. }
        | Assertion::Tapped { player, .. }
        | Assertion::TappedMana { player, .. }
        | Assertion::Decision { player, .. }
        | Assertion::CastAvailable { player, .. }
        | Assertion::ActivationAvailable { player, .. }
        | Assertion::Controls { player, .. }
        | Assertion::FaceDown { player, .. }
        | Assertion::Attacking { player, .. }
        | Assertion::Pt { player, .. }
        | Assertion::Creature { player, .. }
        | Assertion::Monstrous { player, .. }
        | Assertion::Subtype { player, .. }
        | Assertion::Counters { player, .. }
        | Assertion::PlayerCounters { player, .. }
        | Assertion::Colors { player, .. }
        | Assertion::PtIn { player, .. }
        | Assertion::Library { player, .. }
        | Assertion::ManaPool { player, .. }
        | Assertion::Mana { player, .. }
        | Assertion::StackObject {
            controller: player, ..
        }
        | Assertion::Outcome {
            outcome: Ending::Win { player },
        } => *player = other_seat(*player),
        Assertion::CommanderDamage {
            victim, commander, ..
        } => {
            *victim = other_seat(*victim);
            *commander = other_seat(*commander);
        }
        Assertion::PermanentState { object, state } => {
            object.player = other_seat(object.player);
            if let Some(host) = &mut state.attached_to {
                host.player = other_seat(host.player);
            }
            state.enchanted_player = state.enchanted_player.map(other_seat);
        }
        Assertion::ManaValue { object, .. } => object.player = other_seat(object.player),
        Assertion::DayNight { .. }
        | Assertion::Outcome { .. }
        | Assertion::SpellState { .. }
        | Assertion::Stack { .. } => {}
    }
}
