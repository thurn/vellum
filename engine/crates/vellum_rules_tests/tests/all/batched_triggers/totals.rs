//! What an event counts of a stack of alike tokens: each token of it, in the total power of what
//! dies, the permanents untapped in the untap step and the turn's tallies.

use super::*;
use vellum_card::effect::build::{creature, gain_life};
use vellum_card::{FaceIx, Span};
use vellum_kernel::Number as _;
use vellum_kernel::bitboard::Bitboard;
use vellum_kernel::event::Sink;
use vellum_kernel::state::Count;
use vellum_rules::replacement::event::{self, Entry, Reason};

const THAT_MUCH: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Carried,
};

static POWER_WATCHER: CardDef = ench_card!(
    "Test Power Watcher",
    &[Ability::triggered(&Trigger::dies_totaling_power(CREATURE_YOU_CONTROL)).effect(&THAT_MUCH)]
);
static UNTAP_WATCHER: CardDef = ench_card!(
    "Test Untap Watcher",
    &[Ability::triggered(&Trigger::you_untap_in_untap_step(creature())).effect(&THAT_MUCH)]
);

static BECOMES_TAPPED_WATCHER: CardDef = ench_card!(
    "Test Becomes Tapped Watcher",
    &[
        Ability::triggered(&Trigger::becomes_tapped(Subject::A(creature())))
            .effect(&gain_life(Players::You, 1))
    ]
);
static TAP_WATCHER: CardDef = ench_card!(
    "Test Tap Watcher",
    &[
        Ability::triggered(&Trigger::taps(Players::You, Subject::A(creature())))
            .effect(&gain_life(Players::You, 1))
    ]
);
static ONE_OR_MORE_TAP_WATCHER: CardDef = ench_card!(
    "Test One Or More Tap Watcher",
    &[
        Ability::triggered(&Trigger::taps(Players::You, Subject::A(creature())).batched())
            .triggers_once_each_turn()
            .effect(&gain_life(Players::You, 1))
    ]
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &POWER_WATCHER,
    &UNTAP_WATCHER,
    &SOLDIER_TOKEN,
    &BECOMES_TAPPED_WATCHER,
    &TAP_WATCHER,
    &ONE_OR_MORE_TAP_WATCHER,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Power Watcher"),
    (4, "Test Untap Watcher"),
    (4, "Test Soldier Token"),
    (4, "Test Becomes Tapped Watcher"),
    (4, "Test Tap Watcher"),
    (4, "Test One Or More Tap Watcher"),
];
const TALLIES: [(Count, Span); 3] = [
    (Count::CreaturesDied, Span::ThisTurn),
    (Count::CreaturesLeft, Span::ThisTurn),
    (Count::PermanentsSacrificed, Span::ThisTurn),
];

/// A game with `watcher` and one stack of three 1/1 tokens on P0's battlefield, whose table keeps
/// [`TALLIES`].
fn stacked(watcher: &CardDef) -> (GameTable, State<Large>, LargeSlot) {
    let mut t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    t.read_tallies(&TALLIES);
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    put_card(&t, &mut s, Seat::P0, watcher, Zone::Battlefield);
    let soldier = *(s.library(Seat::P0).iter())
        .find(|&&slot| (s.card_def(&t, slot)).is_some_and(|def| def.name == SOLDIER_TOKEN.name))
        .expect("a card with the token's definition");
    let token = s.copiable(soldier).record(&t).0;
    for _ in 0..3 {
        s.board()
            .place_token(Seat::P0, token, FaceIx::FRONT, &[])
            .unwrap();
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    s.coalesce_tokens(|_, _| vellum_kernel::stacks::TokenMerge::AnyTimestamp);
    let stack = *(s.battlefield().iter())
        .find(|&&slot| s.multiplicity(slot) == 3)
        .expect("one stack of three tokens");
    (t, s, stack)
}

fn move_stack(t: &GameTable, s: &mut State<Large>, stack: LargeSlot, to: Zone, reason: Reason) {
    event::move_batch(
        s,
        t,
        &mut Sink::off(),
        Bitboard::single(stack),
        to,
        reason,
        Entry::default(),
    )
    .unwrap();
}

fn tally(t: &GameTable, s: &State<Large>, count: Count) -> i64 {
    s.counted(t, count, Span::ThisTurn, Seat::P0).to_i64()
}

#[test]
fn each_token_of_a_stack_adds_its_power_to_the_total_of_what_dies() {
    let (t, mut s, stack) = stacked(&POWER_WATCHER);
    move_stack(&t, &mut s, stack, Zone::Graveyard, Reason::Destroy);
    assert_eq!(s.triggers().len(), 1);
    assert_eq!(s.triggers()[0].info.amount.to_i64(), 3);
}

#[test]
fn the_tallies_count_each_token_of_a_stack_that_leaves() {
    let (t, mut s, stack) = stacked(&POWER_WATCHER);
    move_stack(&t, &mut s, stack, Zone::Graveyard, Reason::Sacrifice);
    assert_eq!(tally(&t, &s, Count::CreaturesDied), 3);
    assert_eq!(tally(&t, &s, Count::CreaturesLeft), 3);
    assert_eq!(tally(&t, &s, Count::PermanentsSacrificed), 3);

    let (t, mut s, stack) = stacked(&POWER_WATCHER);
    move_stack(&t, &mut s, stack, Zone::Hand, Reason::Effect);
    assert_eq!(tally(&t, &s, Count::CreaturesDied), 0);
    assert_eq!(tally(&t, &s, Count::CreaturesLeft), 3);
}

#[test]
fn each_token_of_a_stack_that_untaps_is_counted() {
    let (t, mut s, stack) = stacked(&UNTAP_WATCHER);
    let life = s.player(Seat::P0).life();
    // Tapped in P0's turn, they untap as P0's next one begins.
    let tap = s.permanent_at(stack).unwrap();
    let _ = s.set_tapped(tap, true);
    let mut x = Scratch::new();
    while s.turn().number() < 3 || s.turn().step() != TurnStep::PrecombatMain {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                let pass = options(&d).position(|opt| opt == Opt::Pass).unwrap_or(0);
                apply(&mut s, &t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    assert_eq!(s.player(Seat::P0).life(), life + 3);
}

/// How much life P0 gains from `watcher` as one stack of three tokens is tapped.
fn gained_as_a_stack_taps(watcher: &CardDef) -> i64 {
    let (t, mut s, stack) = stacked(watcher);
    let before = s.player(Seat::P0).life();
    let permanent = s.permanent_at(stack).unwrap();
    let mut x = Scratch::new();
    let mut game = crate::facade::game::Game::new(&mut s, &t, &mut x.events);
    crate::facade::actions::tap::tap(&mut game, permanent).unwrap();
    assert!(!s.triggers().is_empty(), "the watcher triggers");
    loop {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(_) if s.stack().is_empty() && s.triggers().is_empty() => {
                return s.player(Seat::P0).life() - before;
            }
            Step::Decide(d) => {
                let pass = options(&d).position(|opt| opt == Opt::Pass).unwrap_or(0);
                apply(&mut s, &t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
}

/// CR 603.2c: "An ability triggers only once each time its trigger event occurs. However, it can
/// trigger repeatedly if one event contains multiple occurrences."
#[test]
fn a_tap_trigger_triggers_for_each_token_of_a_stack_unless_it_says_one_or_more() {
    assert_eq!(gained_as_a_stack_taps(&BECOMES_TAPPED_WATCHER), 3);
    assert_eq!(gained_as_a_stack_taps(&TAP_WATCHER), 3);
    assert_eq!(gained_as_a_stack_taps(&ONE_OR_MORE_TAP_WATCHER), 1);
}
