//! Time travel (see CR 701.56a), with test-only cards: what is offered, how the counters change
//! together, and when abilities see it.
//!
//! Implements: none. Exercises time travel's choices and its counters.

use vellum_card::effect::build::{draw, gain_life, permanents, sequence, time_travel, you};
use vellum_card::{
    Ability, CardDef, ChoiceEffect, CounterChoice, Effect, Face, Filter, Governed, ManaCost,
    PermanentRule, Players, Replacement, Rewrite, RuleChange, SUSPEND_CAST, SUSPEND_UPKEEP,
    Subject, Trigger, Types, When,
};

use super::{LAND, cast::Game, cast::cast, mana_stacks::token_stack};
use crate::facade::card::{Castings, FaceIx, Purpose};
use crate::facade::decision::DecisionKind;
use crate::facade::ids::{Slot, SlotId as _};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{
    CardTable, Choice, Decision, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply, next,
};

const TIME: CounterKind = CounterKind::Time;

/// "Time travel. Draw a card." for {0}.
static TRAVEL: CardDef = vellum_card::card(
    "Test Travel",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[time_travel(), draw(you(), 1)]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Each player time travels." for {0}.
static ALL_TRAVEL: CardDef = vellum_card::card(
    "Test Shared Travel",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::TimeTravel(Players::EachPlayer),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "When the last time counter is removed from this permanent, you gain 1 life."
static FADING: CardDef = vellum_card::card(
    "Test Fading",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::triggered(
            &const { Trigger::last_counter_removed(CounterKind::Time) },
        )
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A sorcery with "Suspend 1—{0}".
static LATER: CardDef = vellum_card::card(
    "Test Later",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 1)),
            Ability::suspend(1, ManaCost::NONE),
            SUSPEND_UPKEEP,
            SUSPEND_CAST,
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever one or more counters are put on one or more permanents, you gain 1 life."
static WATCHER: CardDef = vellum_card::card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(
            &const { Trigger::counters_put_on_any(None, Subject::A(Filter::Any)) },
        )
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If one or more time counters would be put on a permanent, twice that many are put on it
/// instead."
static DOUBLER: CardDef = vellum_card::card(
    "Test Doubler",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &Filter::Any,
            Some(TIME),
            false,
            Rewrite::Multiply(2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Creatures can't have time counters put on them."
static BAR: CardDef = vellum_card::card(
    "Test Bar",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::Types(Types::CREATURE)),
                rule: PermanentRule::CantGetCounters(TIME),
            },
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TRAVEL,
    &ALL_TRAVEL,
    &BEAR,
    &FADING,
    &LATER,
    &WATCHER,
    &DOUBLER,
    &BAR,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Travel"),
    (2, "Test Shared Travel"),
    (4, "Test Bear"),
    (2, "Test Fading"),
    (4, "Test Later"),
    (2, "Test Watcher"),
    (1, "Test Doubler"),
    (1, "Test Bar"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts `n` time counters on the object in `slot`, in whichever zone it is.
fn put(g: &mut Game, slot: Slot, n: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let _ = g.s.add_counters(object, TIME, n, false).unwrap();
}

fn time(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, TIME)
}

fn cards_in_hand(g: &Game) -> u32 {
    let hand = g.s.in_zone(Zone::Hand);
    hand.filter(|slot| g.s.object(slot).owner() == Some(g.me))
        .count()
}

/// Casts `spell` from the hand and passes until it resolves, at its first question if it asks.
fn resolve(g: &mut Game, spell: &CardDef) {
    let slot = g.give(g.me, spell.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
}

/// The options of the open pick.
fn offered(g: &mut Game) -> Vec<Opt> {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::TimeTravel);
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .collect()
}

/// Says whether to put a counter on `slot`, which the open question must be about.
fn direct(g: &mut Game, slot: Slot, put: bool) {
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::PutOrRemoveCounter);
    assert!(d.about.contains(slot), "{d:?}");
    g.pick(if put { Opt::Yes } else { Opt::No });
}

#[test]
fn only_what_you_control_or_own_suspended_with_a_time_counter_is_offered() {
    let mut g = game();
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    let stolen = g.give(g.them, FADING.name, Zone::Battlefield);
    let lent = g.give(g.me, FADING.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    let suspended = g.give(g.me, LATER.name, Zone::Exile);
    let their_suspended = g.give(g.them, LATER.name, Zone::Exile);
    let plain = g.give(g.me, BEAR.name, Zone::Exile);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, LATER.name, Zone::Exile);
    for slot in [
        mine,
        stolen,
        lent,
        theirs,
        suspended,
        their_suspended,
        plain,
    ] {
        put(&mut g, slot, 1);
    }
    let (me, them) = (g.me, g.them);
    g.s.board().set_controller(stolen, me);
    g.s.board().set_controller(lent, them);
    resolve(&mut g, &TRAVEL);
    let offered = offered(&mut g);
    assert_eq!(offered.len(), 4, "{offered:?}");
    assert_eq!(offered[0], Opt::Done);
    for slot in [mine, stolen, suspended] {
        assert!(offered.contains(&Opt::Object(slot)), "{slot:?}");
    }
}

#[test]
fn counters_change_in_both_directions_only_once_every_choice_is_made() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let fading = g.give(g.me, FADING.name, Zone::Battlefield);
    let left = g.give(g.me, LATER.name, Zone::Exile);
    for (slot, n) in [(bear, 2), (fading, 1), (left, 3)] {
        put(&mut g, slot, n);
    }
    let hand = cards_in_hand(&g);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Object(fading));
    // The pick leaves the list.
    assert!(!offered(&mut g).contains(&Opt::Object(fading)));
    g.pick(Opt::Object(bear));
    g.pick(Opt::Done);
    // The directions are asked in the order of the picks.
    direct(&mut g, fading, false);
    assert_eq!([bear, fading, left].map(|slot| time(&g, slot)), [2, 1, 3]);
    // Only the resolving spell is there.
    assert_eq!(g.s.stack().len(), 1);
    direct(&mut g, bear, true);
    let _ = g.current();
    assert_eq!([bear, fading, left].map(|slot| time(&g, slot)), [3, 0, 3]);
    // The card was drawn before the ability of the last counter went on the stack.
    assert_eq!(cards_in_hand(&g), hand + 1);
    assert_eq!(g.s.stack().len(), 1);
}

#[test]
fn the_last_counter_of_a_suspended_card_lets_its_owner_cast_it() {
    let mut g = game();
    let later = g.give(g.me, LATER.name, Zone::Exile);
    put(&mut g, later, 1);
    resolve(&mut g, &TRAVEL);
    // With nothing left to pick the picks end without a Done.
    g.pick(Opt::Object(later));
    direct(&mut g, later, false);
    let _ = g.current();
    let top = g.s.stack().last().unwrap();
    assert_eq!(top.source().map(|source| source.slot), Some(later));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
}

#[test]
fn a_suspended_card_gets_a_counter() {
    let mut g = game();
    let later = g.give(g.me, LATER.name, Zone::Exile);
    put(&mut g, later, 1);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Object(later));
    direct(&mut g, later, true);
    assert_eq!(time(&g, later), 2);
}

#[test]
fn counters_put_on_two_permanents_are_one_event() {
    let mut g = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let fading = g.give(g.me, FADING.name, Zone::Battlefield);
    put(&mut g, bear, 1);
    put(&mut g, fading, 1);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Object(bear));
    g.pick(Opt::Object(fading));
    direct(&mut g, bear, true);
    direct(&mut g, fading, true);
    let _ = g.current();
    assert_eq!((time(&g, bear), time(&g, fading)), (2, 2));
    assert_eq!(g.s.stack().len(), 1);
}

/// See CR 122.6 and CR 614.1a: the replacement is about permanents, so the suspended card gets one.
#[test]
fn a_replacement_applies_to_the_counter_put_on_a_permanent() {
    let mut g = game();
    g.give(g.me, DOUBLER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let later = g.give(g.me, LATER.name, Zone::Exile);
    put(&mut g, bear, 1);
    put(&mut g, later, 1);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Object(bear));
    g.pick(Opt::Object(later));
    direct(&mut g, bear, true);
    direct(&mut g, later, true);
    assert_eq!((time(&g, bear), time(&g, later)), (3, 2));
}

#[test]
fn a_permanent_that_cant_get_counters_is_left_as_it_is_and_the_others_change() {
    let mut g = game();
    g.give(g.me, BAR.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let fading = g.give(g.me, FADING.name, Zone::Battlefield);
    put(&mut g, bear, 1);
    put(&mut g, fading, 1);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Object(bear));
    g.pick(Opt::Object(fading));
    direct(&mut g, bear, true);
    direct(&mut g, fading, true);
    assert_eq!((time(&g, bear), time(&g, fading)), (1, 2));
}

#[test]
fn one_token_of_a_stack_loses_its_counter_and_the_others_keep_theirs() {
    let mut g = game();
    let me = g.me;
    let spell = g.give(me, TRAVEL.name, Zone::Hand);
    let mut s = g.s.widen();
    token_stack(&g.t, &mut s, me, &BEAR, 3);
    let stack = s.permanents().slots().sole().expect("one stack");
    let object = s.current(s.object_ref(stack)).unwrap();
    let _ = s.add_counters(object, TIME, 1, false).unwrap();
    let mut x = Scratch::<Large>::new();
    let mut answers = 0;
    loop {
        let Step::Decide(d) = next(&mut s, &g.t, &mut x, &mut Replay) else {
            panic!("the game goes on");
        };
        let option = |i: u16| d.candidates.option(Choice(i));
        let index = |d: &Decision<Large>, wanted: Opt<Large>| {
            (0..d.candidates.len() as u16)
                .find(|&i| d.candidates.option(Choice(i)) == Some(wanted))
                .unwrap()
        };
        let choice = match (answers, d.prompt.purpose) {
            (0, _) => index(
                &d,
                Opt::Cast {
                    slot: spell.to().unwrap(),
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
            ),
            (_, Purpose::TimeTravel) => {
                // The first pick is of one token, and the second offers the two left as one option.
                assert_eq!(d.candidates.len(), 2);
                let again = answers >= 100;
                answers += 100;
                u16::from(!again)
            }
            (_, Purpose::PutOrRemoveCounter) => {
                assert_eq!(option(1), Some(Opt::No));
                answers += 1000;
                1
            }
            _ if answers >= 1000 => break,
            _ => index(&d, Opt::Pass),
        };
        answers += 1;
        apply(&mut s, &g.t, &mut x, &mut Replay, Choice(choice));
    }
    let left =
        (s.permanents().slots()).sorted(|slot| (s.multiplicity(slot), s.counters_of(slot, TIME)));
    assert_eq!(left, [(1, 0), (2, 1)]);
}

#[test]
fn choosing_nothing_still_draws() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    put(&mut g, bear, 1);
    let hand = cards_in_hand(&g);
    resolve(&mut g, &TRAVEL);
    g.pick(Opt::Done);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(time(&g, bear), 1);
    assert_eq!(cards_in_hand(&g), hand + 1);
}

#[test]
fn with_no_time_counter_nothing_is_asked_and_the_card_is_drawn() {
    let mut g = game();
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let hand = cards_in_hand(&g);
    resolve(&mut g, &TRAVEL);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
    assert_eq!(cards_in_hand(&g), hand + 1);
}

#[test]
fn each_player_chooses_from_the_caster_on_before_any_counter_changes() {
    let mut g = game();
    let mine = g.give(g.me, FADING.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    put(&mut g, mine, 1);
    put(&mut g, theirs, 1);
    resolve(&mut g, &ALL_TRAVEL);
    assert_eq!(g.current().player, g.me);
    g.pick(Opt::Object(mine));
    direct(&mut g, mine, false);
    assert_eq!(g.current().player, g.them);
    assert_eq!(offered(&mut g), [Opt::Done, Opt::Object(theirs)]);
    assert_eq!(time(&g, mine), 1);
    g.pick(Opt::Object(theirs));
    direct(&mut g, theirs, true);
    assert_eq!((time(&g, mine), time(&g, theirs)), (0, 2));
}

#[test]
fn the_words_say_who_time_travels() {
    let render = |def: &CardDef| vellum_card_text::render_face(def, FaceIx::FRONT);
    assert_eq!(render(&TRAVEL), "Time travel. Draw a card.");
    assert_eq!(render(&ALL_TRAVEL), "Each player time travels.");
}
