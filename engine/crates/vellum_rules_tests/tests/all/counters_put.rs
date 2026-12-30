//! Abilities that trigger on counters put on a permanent ("whenever one or more +1/+1
//! counters are put on this creature", "whenever a +1/+1 counter is put on"), and adapt, each
//! shown with test cards.
//!
//! Each listener gains a different amount of life each time it triggers, so a life total shows
//! which abilities triggered and how many times.

use vellum_card::effect::build::{add_counters, gain_life, modify, permanents, sequence, you};
use vellum_card::{
    Comparison, Condition, CounterKind, Duration, Keywords, LayerSpec, Modification, Players,
    Replacement, Span, Tally,
};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Objects, Subject, Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A creature card of the test pool, with its abilities.
macro_rules! creature {
    ($name:expr, $abilities:expr $(,)?) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                power: Some(2),
                toughness: Some(2),
                abilities: $abilities,
                ..Face::EMPTY
            }],
        )
    };
}

/// "{0}: Adapt 2. Whenever one or more +1/+1 counters are put on this creature, you gain 10
/// life."
static ADAPTER: CardDef = creature!(
    "Test Adapter",
    &[
        Ability::activated(Cost::NONE).effect(&Effect::Adapt(2)),
        Ability::triggered(
            &const { Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This).batched() }
        )
        .effect(&gain_life(you(), 10)),
    ],
);
/// "Whenever a +1/+1 counter is put on this creature, you gain 1 life."
static TALLY: CardDef = creature!(
    "Test Tally",
    &[Ability::triggered(
        &const { Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This) }
    )
    .effect(&gain_life(you(), 1))],
);
/// "This creature enters with two +1/+1 counters on it. Whenever one or more +1/+1 counters
/// are put on this creature, you gain 200 life."
static GROWN: CardDef = creature!(
    "Test Grown",
    &[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(
            &const { Trigger::counters_put(Some(CounterKind::PlusOne), Subject::This).batched() }
        )
        .effect(&gain_life(you(), 200)),
    ],
);
/// "Whenever one or more counters are put on a creature, you gain 100 life."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::counters_put(None, Subject::A(CREATURE)).batched() },
        )
        .effect(&gain_life(you(), 100))])],
);
/// "Whenever one or more counters are put on a creature, you gain 50 life. This ability
/// triggers only once each turn."
static ONCE_WATCHER: CardDef = vellum_card::definition::card(
    "Test Once Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::counters_put(None, Subject::A(CREATURE)).batched() },
        )
        .effect(&gain_life(you(), 50))
        .triggers_once_each_turn()])],
);
/// "Whenever a counter is put on a creature, you gain 50 life. This ability triggers only once
/// each turn."
static ONCE_COUNTER: CardDef = vellum_card::definition::card(
    "Test Once Counter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::counters_put(None, Subject::A(CREATURE)) },
        )
        .effect(&gain_life(you(), 50))
        .triggers_once_each_turn()])],
);
/// "Whenever one or more counters are put on a creature, if it's the first time counters have been
/// put on that creature this turn, you gain 7 life."
static FIRST_WATCHER: CardDef = vellum_card::definition::card(
    "Test First Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::counters_put(None, Subject::A(CREATURE)).batched() },
        )
        .only_if(&vellum_card::Condition::FirstCountersThisTurn(
            Objects::TriggeredOn,
        ))
        .effect(&gain_life(you(), 7))])],
);
/// "I, II - You gain 1 life", on an enchantment creature.
static SAGA: CardDef = vellum_card::definition::card(
    "Test Saga",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::CREATURE),
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[
            vellum_card::Subtype::Saga,
        ])),
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::chapters::<1, 2>().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);
/// "Put a +1/+1 counter on each creature."
static GROWTH: CardDef = vellum_card::definition::card(
    "Test Growth",
    &[Face {
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::AddCounters {
            objects: Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: CREATURE,
            },
            kind: CounterKind::PlusOne,
            count: Amount::Fixed(1),
        })],
        ..Face::EMPTY
    }],
);

/// "This creature has double strike as long as two or more counters have been put on permanents you
/// control this turn."
static SCORER: CardDef = creature!(
    "Test Counter Scorer",
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::CountersPutOnYourPermanents(None),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })],
);
/// "Put a +1/+1 counter on each creature. They gain vigilance until end of turn."
static RALLY: CardDef = vellum_card::definition::card(
    "Test Rally",
    &[Face {
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            add_counters(permanents(CREATURE), CounterKind::PlusOne, 1),
            modify(
                permanents(CREATURE),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]))],
        ..Face::EMPTY
    }],
);

/// "This creature has double strike as long as you've put a counter on a creature this turn."
static PUTTER: CardDef = creature!(
    "Test Counter Putter",
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::PutCounterOnThisTurn(Players::You, &CREATURE)),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ADAPTER,
    &TALLY,
    &GROWN,
    &WATCHER,
    &ONCE_WATCHER,
    &ONCE_COUNTER,
    &GROWTH,
    &FIRST_WATCHER,
    &SAGA,
    &SCORER,
    &RALLY,
    &PUTTER,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, ADAPTER.name),
    (2, TALLY.name),
    (1, GROWN.name),
    (1, WATCHER.name),
    (1, ONCE_WATCHER.name),
    (1, ONCE_COUNTER.name),
    (2, GROWTH.name),
    (1, FIRST_WATCHER.name),
    (1, SAGA.name),
    (2, SCORER.name),
    (1, RALLY.name),
    (1, PUTTER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts a card of the starting player's onto the battlefield, with the layers current.
fn mine(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    slot
}

/// The starting player's life gained so far.
fn gained(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life()) - 20
}

/// Puts `n` counters of `kind` on the permanent in `slot` by an effect, then resolves every
/// trigger.
fn put(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::zones::counters::add(
        &mut game,
        permanent,
        kind,
        n,
        crate::facade::zones::counters::Putter::effect(crate::facade::ids::Seat::P0),
    )
    .unwrap();
    resolve_all(&g.t, &mut g.s, &mut g.x);
}

/// The permanent in `slot` adapts `n`, then every trigger resolves.
fn adapt(g: &mut Game, slot: Slot, n: u8) -> bool {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let adapted = crate::facade::actions::adapt::adapt(&mut game, permanent, n, g.me).unwrap();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    adapted
}

fn plus_ones(g: &Game, slot: Slot) -> u8 {
    vellum_kernel::UnsignedNumber::to_u8_saturating(g.s.counters_of(slot, CounterKind::PlusOne))
}

#[test]
fn adapt_with_no_counters_puts_n_and_triggers_once() {
    let mut g = game();
    let adapter = mine(&mut g, ADAPTER.name);
    assert!(adapt(&mut g, adapter, 2));
    assert_eq!(plus_ones(&g, adapter), 2);
    assert_eq!(gained(&g), 10);
}

#[test]
fn adapt_with_a_counter_does_nothing_and_triggers_nothing() {
    let mut g = game();
    let adapter = mine(&mut g, ADAPTER.name);
    put(&mut g, adapter, CounterKind::PlusOne, 1);
    assert_eq!(gained(&g), 10);
    assert!(!adapt(&mut g, adapter, 2));
    assert_eq!(plus_ones(&g, adapter), 1);
    assert_eq!(gained(&g), 10, "nothing more triggered");
}

#[test]
fn adapt_works_again_once_its_counters_are_removed() {
    let mut g = game();
    let adapter = mine(&mut g, ADAPTER.name);
    assert!(adapt(&mut g, adapter, 2));
    let permanent = g.s.permanent_at(adapter).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::zones::counters::remove(&mut game, permanent, CounterKind::PlusOne, 2, None)
        .unwrap();
    assert_eq!(plus_ones(&g, adapter), 0);
    assert!(adapt(&mut g, adapter, 2));
    assert_eq!(plus_ones(&g, adapter), 2);
    assert_eq!(gained(&g), 20);
}

#[test]
fn one_or_more_triggers_once_for_three_counters_and_a_counter_three_times() {
    let mut g = game();
    let adapter = mine(&mut g, ADAPTER.name);
    let tally = mine(&mut g, TALLY.name);
    put(&mut g, adapter, CounterKind::PlusOne, 3);
    assert_eq!(gained(&g), 10, "once for one placement of three counters");
    put(&mut g, tally, CounterKind::PlusOne, 3);
    assert_eq!(gained(&g), 10 + 3, "once for each of the three counters");
}

#[test]
fn minus_one_counters_do_not_trigger_a_plus_one_ability() {
    let mut g = game();
    let adapter = mine(&mut g, ADAPTER.name);
    mine(&mut g, WATCHER.name);
    put(&mut g, adapter, CounterKind::MinusOne, 1);
    assert_eq!(gained(&g), 100, "only the ability on any kind of counter");
}

#[test]
fn counters_a_permanent_enters_with_are_put_on_it() {
    // CR 122.6: "an object that's given counters as it enters the battlefield."
    let mut g = game();
    mine(&mut g, WATCHER.name);
    let grown = g.give(g.me, GROWN.name, Zone::Hand);
    crate::facade::replacement::event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        grown,
        Zone::Battlefield,
        crate::facade::replacement::event::Reason::Effect,
    )
    .unwrap();
    assert_eq!(plus_ones(&g, grown), 2);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(gained(&g), 200 + 100);
}

#[test]
fn one_or_more_triggers_once_for_each_creature_one_instruction_puts_counters_on() {
    // A ruling of Enduring Scalelord: "If +1/+1 counters are put on multiple creatures you
    // control (other than Enduring Scalelord) at the same time, Enduring Scalelord's ability
    // will trigger once for each of those creatures."
    let mut g = game();
    mine(&mut g, WATCHER.name);
    mine(&mut g, ADAPTER.name);
    mine(&mut g, TALLY.name);
    mine(&mut g, TALLY.name);
    let growth = g.give(g.me, GROWTH.name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(growth));
    g.pass_both();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(
        gained(&g),
        3 * 100 + 10 + 1 + 1,
        "the watcher once for each of the three creatures, each creature's own once"
    );
}

#[test]
fn a_once_each_turn_ability_triggers_once_for_counters_on_several_creatures() {
    let mut g = game();
    mine(&mut g, ONCE_WATCHER.name);
    mine(&mut g, TALLY.name);
    mine(&mut g, TALLY.name);
    for _ in 0..2 {
        let growth = g.give(g.me, GROWTH.name, Zone::Hand);
        g.main(g.me);
        g.pick(cast(growth));
        // Pass only while something waits, so the turn stays in the main phase.
        while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
            g.decide();
            g.choose(crate::facade::Choice(0));
        }
    }
    assert_eq!(
        gained(&g),
        50 + 2 * (1 + 1),
        "the watcher only for the first spell, each creature's own both times"
    );
}

#[test]
fn the_first_time_each_turn_is_of_each_creature_and_of_any_kind() {
    let mut g = game();
    mine(&mut g, FIRST_WATCHER.name);
    let tally = mine(&mut g, TALLY.name);
    let adapter = mine(&mut g, ADAPTER.name);
    put(&mut g, tally, CounterKind::MinusOne, 1);
    assert_eq!(gained(&g), 7);
    put(&mut g, tally, CounterKind::Flying, 1);
    assert_eq!(gained(&g), 7, "a second kind is a second time");
    put(&mut g, adapter, CounterKind::Flying, 1);
    assert_eq!(gained(&g), 14, "each creature has a first time of its own");
    g.s.begin_turn(&g.t).unwrap();
    put(&mut g, tally, CounterKind::Flying, 1);
    assert_eq!(gained(&g), 21, "a new turn");
}

#[test]
fn counters_put_before_the_ability_was_there_were_the_first_time() {
    let mut g = game();
    let tally = mine(&mut g, TALLY.name);
    put(&mut g, tally, CounterKind::Flying, 1);
    mine(&mut g, FIRST_WATCHER.name);
    put(&mut g, tally, CounterKind::Flying, 1);
    assert_eq!(gained(&g), 0);
}

#[test]
fn the_lore_counter_of_a_precombat_main_phase_is_put_on_the_saga() {
    let mut g = game();
    mine(&mut g, FIRST_WATCHER.name);
    mine(&mut g, WATCHER.name);
    mine(&mut g, SAGA.name);
    crate::facade::saga::advance(&mut g.s, &g.t, &mut g.x.events, g.me).unwrap();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(gained(&g), 100 + 7 + 1);
}

/// In the large layout, two alike tokens with "whenever a counter is put on a creature" that
/// triggers only once each turn are one token stack. Three counters put at once are three
/// occurrences of the event, but each token's ability triggers once: twice in all.
#[test]
fn a_once_each_turn_stack_triggers_once_for_each_token_for_three_counters() {
    use crate::facade::replacement::event::Sink;
    use crate::facade::{Choice, DecisionKind, Large, Replay, Scratch, Step, apply, next};
    use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
    use vellum_kernel::query::Copiable;
    use vellum_kernel::zone::Place;

    let mut g = game();
    let me = g.me;
    mine(&mut g, ADAPTER.name);
    let mut large = g.s.widen();
    let card = g.t.index_of::<LargeCardIx>(&ONCE_COUNTER).unwrap();
    let stack = LargeSlot::pool()
        .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    large
        .make_token_stack(&g.t, stack, me, Copiable::of_card(card), 2)
        .unwrap();
    large
        .move_object(&mut Sink::off(), stack, Zone::Battlefield, Place::Top)
        .unwrap();
    let mut x = Scratch::<Large>::new();
    crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
    let adapter = large
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| large.definition_name(&g.t, slot) == ADAPTER.name)
        .expect("the creature");
    let permanent = large.permanent_at(adapter).expect("a permanent");
    let mut game = crate::facade::game::Game::new(&mut large, &g.t, &mut x.events);
    crate::facade::zones::counters::add(
        &mut game,
        permanent,
        CounterKind::PlusOne,
        3,
        crate::facade::zones::counters::Putter::effect(crate::facade::ids::Seat::P0),
    )
    .unwrap();
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                break;
            }
            Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    assert_eq!(
        vellum_kernel::Number::to_i64(large.player(me).life()) - 20,
        2 * 50 + 10,
        "each token's ability once, and the creature's own one-or-more ability once"
    );
}

/// The counters one instruction puts are counted for the turn, which begins a static ability that
/// reads the count, before the next instruction finds the creatures it affects.
#[test]
fn an_instruction_after_counters_are_put_reads_a_static_ability_that_counts_them() {
    let mut g = game();
    let creatures = [mine(&mut g, SCORER.name), mine(&mut g, SCORER.name)];
    let rally = g.give(g.me, RALLY.name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(rally));
    g.pass_both();
    for creature in creatures {
        assert_eq!(plus_ones(&g, creature), 1);
        let keywords = g.s.derived(creature).keywords;
        assert!(keywords.contains(Keywords::VIGILANCE));
        assert!(keywords.contains(Keywords::DOUBLE_STRIKE));
    }
}

/// Puts a flying counter by an effect of `by`'s on the permanent in `slot`.
fn put_by(g: &mut Game, slot: Slot, by: crate::facade::ids::Seat) {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::zones::counters::add(
        &mut game,
        permanent,
        CounterKind::Flying,
        1,
        crate::facade::zones::counters::Putter::effect(by),
    )
    .unwrap();
}

#[test]
fn a_counter_counts_for_the_player_who_put_it_on_a_permanent_of_the_kind_asked_about() {
    let mut g = game();
    let asks = mine(&mut g, PUTTER.name);
    let land = mine(&mut g, LAND.name);
    let theirs = g.give(g.them, TALLY.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    let doubled = |g: &mut Game| {
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        g.s.derived(asks).keywords.contains(Keywords::DOUBLE_STRIKE)
    };
    put_by(&mut g, asks, them);
    assert!(!doubled(&mut g), "an opponent put it on your creature");
    put_by(&mut g, land, me);
    assert!(!doubled(&mut g), "you put it on a land");
    put_by(&mut g, theirs, me);
    assert!(doubled(&mut g), "you put it on an opponent's creature");
    g.s.begin_turn(&g.t).unwrap();
    assert!(!doubled(&mut g), "a new turn");
}
