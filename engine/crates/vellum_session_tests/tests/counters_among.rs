//! The prompt of a cost that removes counters from among permanents (Iron Spider, Stark
//! Upgrade's "Remove two +1/+1 counters from among artifacts you control"), answered by clicks:
//! a click takes one counter from a permanent, a second click a second one, and with one way
//! to pay there is no question.

use crate::play;

use play::{Play, cards};
use vellum_cards::names::{
    FOREST, IRON_SPIDER_STARK_UPGRADE, ISLAND, ORNITHOPTER, QUILLED_GREATWURM,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};

const PLUS: CounterKind = CounterKind::PlusOne;
const LANDS: Permanent = Permanent::new(ISLAND);

/// Iron Spider with three +1/+1 counters and an Ornithopter with one.
const TWO_HOLDERS: Scenario = Scenario::new("counters on two artifacts")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(IRON_SPIDER_STARK_UPGRADE).counters(PLUS, 3),
            Permanent::new(ORNITHOPTER).counters(PLUS, 1),
            LANDS,
            LANDS,
        ],
    )
    .library(P0, &[ISLAND; 4]);

/// Iron Spider alone with three +1/+1 counters.
const ONE_HOLDER: Scenario = Scenario::new("counters on one artifact")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(IRON_SPIDER_STARK_UPGRADE).counters(PLUS, 3),
            LANDS,
            LANDS,
        ],
    )
    .library(P0, &[ISLAND; 4]);

fn draws(c: &Candidate) -> bool {
    matches!(c, Candidate::Activate { ability: 1, .. })
}

/// How many counters are on the permanent in `slot`.
fn left(play: &Play, slot: ObjectId) -> i64 {
    let object = play.view.objects.iter().find(|o| o.slot == slot).unwrap();
    object.counters.iter().map(|c| c.count).sum()
}

#[test]
fn a_second_click_takes_a_second_counter() {
    let mut play = Play::scenario(&TWO_HOLDERS);
    let find = |play: &Play, name| play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let spider = find(&play, IRON_SPIDER_STARK_UPGRADE);
    let thopter = find(&play, ORNITHOPTER);
    play.choose(draws);
    assert!(play.decision().prompt.is(Purpose::RemoveCountersAmong));
    let state = |picked: u8, marks: String, submit: &str| {
        format!(
            "pick remove-counters-among: Remove two +1/+1 counters from among artifacts you \
             control.\npicked {picked} of 2\n{marks}\ncancel[Cancel] {submit}\n"
        )
    };
    let eligible = |on: &[ObjectId]| format!("eligible {}", cards(on));
    assert_eq!(
        play.prompt(),
        state(0, eligible(&[spider, thopter]), "confirm(Submit 0)")
    );
    // The Ornithopter's only counter is taken: it is picked, and only Iron Spider is open.
    let one = play.on(thopter).unwrap();
    assert!(one.contains("picked 1 of 2"), "{one}");
    assert!(one.contains(&eligible(&[spider])), "{one}");
    // A click on a permanent with no other counter takes the pick back.
    let none = play.on(thopter).unwrap();
    assert!(none.contains("picked 0 of 2"), "{none}");
    // Iron Spider has more, so it stays open for its second counter.
    let first = play.on(spider).unwrap();
    assert!(first.contains(&eligible(&[spider, thopter])), "{first}");
    let second = play.on(spider).unwrap();
    assert!(second.contains("picked 2 of 2"), "{second}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!((left(&play, spider), left(&play, thopter)), (1, 1));
}

#[test]
fn one_way_to_pay_asks_nothing() {
    let mut play = Play::scenario(&ONE_HOLDER);
    play.choose(draws);
    assert!(!play.decision().prompt.is(Purpose::RemoveCountersAmong));
    let spider = play.named(IRON_SPIDER_STARK_UPGRADE, ZoneName::Battlefield, Side::YOU)[0];
    assert_eq!(left(&play, spider), 1);
}

/// Quilled Greatwurm in the graveyard, and two creatures with counters of different kinds.
const TWO_KINDS: Scenario = Scenario::new("counters of any kinds on two creatures")
    .at(3, P0, TurnStep::PrecombatMain)
    .graveyard(P0, &[QUILLED_GREATWURM])
    .permanents(
        P0,
        &[
            Permanent::new(IRON_SPIDER_STARK_UPGRADE).counters(PLUS, 4),
            Permanent::new(ORNITHOPTER).counters(CounterKind::Charge, 4),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
        ],
    )
    .library(P0, &[ISLAND; 4]);

/// "Six counters from among creatures": each click takes a counter of whatever kind the
/// creature has, and the title names no kind.
#[test]
fn counters_of_any_kinds_are_picked_together() {
    let mut play = Play::scenario(&TWO_KINDS);
    let find = |play: &Play, name| play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let spider = find(&play, IRON_SPIDER_STARK_UPGRADE);
    let thopter = find(&play, ORNITHOPTER);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    let opened = play.prompt();
    assert!(
        opened.contains("Remove six counters from among creatures you control."),
        "{opened}"
    );
    for on in [spider, spider, spider, thopter, thopter] {
        play.on(on).unwrap();
    }
    let last = play.on(thopter).unwrap();
    assert!(last.contains("picked 6 of 6"), "{last}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!((left(&play, spider), left(&play, thopter)), (1, 1));
}
