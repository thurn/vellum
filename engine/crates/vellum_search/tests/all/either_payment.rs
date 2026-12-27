//! The rollout policy's answer to a choice of ways to pay as an effect resolves
//! (`Purpose::MayPayEither`), as Highway Robbery's "you may discard a card or sacrifice a land":
//! it gives what it can spare and otherwise declines. The same question asks Indulgent
//! Tormentor's opponent for a creature or 3 life.

use vellum_cards::CARDS;
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Opt, Replay, Scratch, Step, Zone, ZoneKey, apply, next, observe};
use vellum_scenario::{P0, P1, Scenario, position};
use vellum_search::RolloutPolicy;

const ROBBERY: &str = "Highway Robbery";
const MOUNTAIN: &str = "Mountain";

/// Casts Highway Robbery with `lands` Mountains in play and `hand` beside it, lets the policy
/// answer what it asks, and returns the cards left in hand and the lands left in play.
fn after_robbery(hand: &'static [&'static str], lands: &'static [&'static str]) -> (u32, u32) {
    let scenario = Scenario::new("a rollout pays for Highway Robbery")
        .hand(P0, hand)
        .battlefield(P0, lands)
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[MOUNTAIN; 6]);
    let (t, mut s) = position(&CARDS, &scenario).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut x = Scratch::new();
    let mut asked = false;
    for _ in 0..100 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let asks = d.prompt.purpose == Purpose::MayPayEither;
        asked |= asks;
        let choice = if asked && !s.stack().is_empty() {
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else if asked {
            break;
        } else {
            (0..d.len())
                .map(|i| Choice(i as u16))
                .find(|&c| {
                    matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. })
                        if s.definition_name(&t, slot) == ROBBERY)
                })
                .unwrap_or(Choice(0))
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert!(asked, "Highway Robbery never asked");
    let count = |zone| s.zone(ZoneKey::Of(P0, zone)).count();
    (count(Zone::Hand), count(Zone::Battlefield))
}

/// With no other card, a seat that needs its lands draws nothing.
#[test]
fn a_rollout_keeps_the_lands_it_needs() {
    assert_eq!(after_robbery(&[ROBBERY], &[MOUNTAIN; 3]), (0, 3));
}

/// A land in hand is given before a land in play.
#[test]
fn a_rollout_discards_a_spare_land_to_draw_two() {
    assert_eq!(after_robbery(&[ROBBERY, MOUNTAIN], &[MOUNTAIN; 3]), (2, 3));
}

/// With more lands than it needs and no card to discard, it gives one of them.
#[test]
fn a_rollout_sacrifices_a_land_it_can_spare() {
    assert_eq!(after_robbery(&[ROBBERY], &[MOUNTAIN; 7]), (2, 6));
}

/// Starts at the end of player 1's turn with Indulgent Tormentor on player 0's side and player 1
/// at `life` with no creature, lets the policy answer player 1's choice, and returns the life
/// player 1 has left.
fn after_tormentor(life: i16) -> i64 {
    let scenario = Scenario::new("a rollout answers Indulgent Tormentor")
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &["Indulgent Tormentor"])
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[MOUNTAIN; 6])
        .life(P1, life);
    let (t, mut s) = position(&CARDS, &scenario).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut x = Scratch::new();
    let mut asked = false;
    for _ in 0..100 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let asks = d.prompt.purpose == Purpose::MayPayEither;
        if asked && !asks {
            break;
        }
        asked |= asks;
        let choice = if asks {
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else {
            Choice(0)
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert!(asked, "Indulgent Tormentor never asked");
    s.player(P1).life().into()
}

/// A healthy seat pays 3 life to keep a card from its opponent.
#[test]
fn a_rollout_pays_life_it_can_spare() {
    assert_eq!(after_tormentor(20), 17);
}

/// A seat at exactly 3 life may pay, and would die of it.
#[test]
fn a_rollout_never_pays_itself_dead() {
    assert_eq!(after_tormentor(3), 3);
}
