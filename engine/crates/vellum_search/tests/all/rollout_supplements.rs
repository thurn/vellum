//! The rollout policy at the choices that sticker sheets and Attraction decks bring.

use vellum_card::{AttractionPrint, CounterKind, SheetId};
use vellum_cards::{CARDS, names};
use vellum_engine::{Choice, Decision, Large, Scratch, Seat, Step, observe};
use vellum_scenario::prelude::{ME, Resolve};
use vellum_scenario::{Action, Live, P0, P1, Scenario, position_in};
use vellum_search::RolloutPolicy;

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = names::GRIZZLY_BEARS;
const THOPTER: &str = names::ORNITHOPTER;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOOTH: AttractionPrint = AttractionPrint(49);
const OTHER_BOOTH: AttractionPrint = AttractionPrint(50);
const SHEETS: &[SheetId] = &[SheetId::new(1)];

/// Ticketomaton in hand with a second creature to put a sticker on, and two secret zones whose
/// order the players of the scenarios below swap.
const ASSIGNS: Scenario = Scenario::new("two creatures can take a sticker")
    .hand(P0, &[ROBOT])
    .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .sticker_sheets(P0, SHEETS)
    .library(P0, &[names::FOREST, names::ISLAND])
    .library(P1, &[names::SWAMP, names::PLAINS])
    .attractions(P0, &[BOOTH, OTHER_BOOTH]);

/// A game in `Large`, which alone keeps an Attraction deck.
fn live(scenario: &Scenario) -> Live<Large> {
    let (table, state) = position_in::<Large>(&CARDS, scenario).unwrap();
    Live::from_position(table, state)
}

/// Casts Ticketomaton and resolves it and its trigger.
fn cast_robot(live: &mut Live<Large>) {
    for action in [ME.casts(ROBOT), Resolve, Resolve] {
        live.act(action).unwrap();
    }
}

/// The open decision, which `seat` makes.
fn asked(live: &mut Live<Large>, next: Action, seat: Seat) -> Decision<Large> {
    let Step::Decide(d) = live.position(next).unwrap() else {
        panic!("the game is over");
    };
    assert_eq!(d.decider, seat, "{d:?}");
    d
}

/// Has the rollout policy answer `d` with one of the answers offered, and returns it.
fn answer(live: &mut Live<Large>, d: &Decision<Large>) -> (Choice, Action) {
    let t = live.table();
    let mut x = Scratch::new();
    let obs = observe(live.state(), t, &mut x, d.decider);
    let choice = RolloutPolicy::new(t).choose(t, obs, d);
    let picked = (live.picks(d).into_iter())
        .find(|&(c, _)| c == choice)
        .unwrap_or_else(|| panic!("{choice:?} is not offered by {d:?}"));
    live.act(picked.1).unwrap();
    picked
}

fn offered(live: &Live<Large>, d: &Decision<Large>) -> Vec<Action> {
    live.picks(d)
        .into_iter()
        .map(|(_, action)| action)
        .collect()
}

/// The objects a decision offers, by name.
fn named(live: &Live<Large>, d: &Decision<Large>) -> Vec<&'static str> {
    (live.picks(d).into_iter())
        .filter_map(|(c, _)| live.name_of(d, c))
        .collect()
}

#[test]
fn rollout_answers_both_sticker_questions_whatever_the_secret_orders() {
    const SWAPPED: Scenario = ASSIGNS
        .library(P0, &[names::ISLAND, names::FOREST])
        .library(P1, &[names::PLAINS, names::SWAMP])
        .attractions(P0, &[OTHER_BOOTH, BOOTH]);
    let [first, second] = [&ASSIGNS, &SWAPPED].map(|scenario| {
        let mut live = live(scenario);
        cast_robot(&mut live);
        let object = asked(&mut live, ME.picks_up_to(BEARS), P0);
        let objects = offered(&live, &object);
        let names = named(&live, &object);
        assert!(
            names.contains(&BEARS) && names.contains(&ROBOT),
            "{names:?}"
        );
        live.act(ME.picks_up_to(BEARS)).unwrap();
        let sticker = asked(&mut live, ME.puts_sticker(0, 3), P0);
        let stickers = offered(&live, &sticker);
        assert!(stickers.len() > 2, "{stickers:?}");
        answer(&mut live, &sticker);
        (objects, stickers)
    });
    assert_eq!(first, second);

    let mut live = live(&ASSIGNS);
    cast_robot(&mut live);
    let object = asked(&mut live, ME.picks_up_to(BEARS), P0);
    answer(&mut live, &object);
    // It may decline the object, which ends the questions.
    if let Step::Decide(next) = live.position(ME.puts_sticker(0, 3)).unwrap()
        && next.prompt.purpose == vellum_engine::card::Purpose::ChooseSticker
    {
        assert_eq!(next.decider, P0);
        answer(&mut live, &next);
    }
}

#[test]
fn rollout_is_asked_nothing_without_supplies() {
    const BARE: Scenario = Scenario::new("no sheets and no Attraction deck")
        .hand(P0, &[ROBOT, names::DEADBEAT_ATTENDANT])
        .battlefield(
            P0,
            &[
                BEARS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        );
    let mut live = live(&BARE);
    cast_robot(&mut live);
    for action in [ME.casts(names::DEADBEAT_ATTENDANT), Resolve, Resolve] {
        live.act(action).unwrap();
    }
    live.act(ME.player_counters(CounterKind::Ticket, 1))
        .unwrap();
}

#[test]
fn rollout_is_not_offered_a_creature_it_controls_but_does_not_own() {
    const STOLEN: Scenario = Scenario::new("Act of Treason takes a creature before Ticketomaton")
        .hand(P0, &[names::ACT_OF_TREASON, ROBOT])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[THOPTER])
        .sticker_sheets(P0, SHEETS);
    let mut live = live(&STOLEN);
    for action in [
        ME.casts(names::ACT_OF_TREASON),
        ME.targets(THOPTER),
        Resolve,
    ] {
        live.act(action).unwrap();
    }
    cast_robot(&mut live);
    let object = asked(&mut live, ME.picks_up_to(BEARS), P0);
    let names = named(&live, &object);
    assert!(names.contains(&BEARS), "{names:?}");
    assert!(
        !names.contains(&THOPTER),
        "another player's card: {names:?}"
    );
    answer(&mut live, &object);
}
