//! "[It] can't have counters put on it for as long as this artifact remains on the battlefield."
//! (`PermanentRule::CantGetAnyCounters`), where a cost or a turn-based action would put them: a
//! loyalty ability can't be activated if its cost puts counters ([CR 118.3]): "A player can't pay a
//! cost without having the necessary resources to pay it fully." Shown with test cards, since a
//! creature with loyalty abilities loses the loyalty it has as well when a real card says this.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_card::effect::build::{change_rule, gain_life, move_counter, target, this, you};
use vellum_card::{
    Ability, CardDef, Cost, CounterKind, Duration, Face, Governed, ObjectAbility, PermanentRule,
    Players, RuleChange, SourceBound, Subtype, SubtypeWords, Subtypes, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::Game;
use super::events::resolve_all;
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

static BARRED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: target(),
        rule: PermanentRule::CantGetAnyCounters,
    },
    when: When::AsUsual,
};
/// "{T}: Target creature can't have counters put on it for as long as this artifact remains on the
/// battlefield."
static BAR: CardDef = vellum_card::definition::card(
    "Test Bar",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &BARRED,
                Duration::WhileSource(SourceBound::REMAINS),
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Planeswalkers' loyalty abilities you activate cost an additional [+1] to activate."
static DEARER: CardDef = vellum_card::definition::card(
    "Test Dearer",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LoyaltyCosts(1),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A creature with loyalty abilities, as an animated planeswalker is.
static WALKER: CardDef = vellum_card::definition::card(
    "Test Animated Walker",
    &[Face {
        types: Types::CREATURE.union(Types::PLANESWALKER),
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::loyalty(1).effect(&gain_life(you(), 1)),
            Ability::loyalty(0).effect(&gain_life(you(), 2)),
            Ability::loyalty(-1).effect(&gain_life(you(), 3)),
            Ability::activated(Cost::loyalty_x()).effect(&gain_life(you(), 4)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "{T}: Move a +1/+1 counter from this creature onto target creature."
static GIVER: CardDef = vellum_card::definition::card(
    "Test Giver",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::PlusOne, this(), target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static SAGA: CardDef = vellum_card::definition::card(
    "Test Summon",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::CREATURE),
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Saga])),
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::chapters::<1, 2>().effect(&gain_life(you(), 1)),
            Ability::chapter(3).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BAR, &DEARER, &WALKER, &GIVER, &SAGA]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, BAR.name),
    (2, DEARER.name),
    (2, WALKER.name),
    (2, GIVER.name),
    (2, SAGA.name),
];

const fn ability(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(opt))
}

/// Activates the artifact in `bar` on it.
fn bar_it(g: &mut Game, bar: Slot, slot: Slot) {
    g.pick(ability(bar, 0));
    // A sole target is not asked about.
    if g.current().kind == DecisionKind::Target {
        g.pick_object(slot);
    }
    resolve_all(&g.t, &mut g.s, &mut g.x);
}

fn give_counters(g: &mut Game, slot: Slot, kind: CounterKind, count: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let _ = g.s.add_counters(object, kind, count, false).unwrap();
}

#[test]
fn a_loyalty_cost_that_puts_counters_cant_be_paid() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bar = g.give(me, BAR.name, Zone::Battlefield);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    give_counters(&mut g, walker, CounterKind::Loyalty, 2);
    g.main(me);
    assert!(offers(&mut g, ability(walker, 0)));
    bar_it(&mut g, bar, walker);
    let offered = |g: &mut Game| [0, 1, 2, 3].map(|i| offers(g, ability(walker, i)));
    assert_eq!(offered(&mut g), [false, true, true, true]);

    // [0] now costs [+1] and [−1] costs [0] (see CR 606.5).
    g.give(me, DEARER.name, Zone::Battlefield);
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(offered(&mut g), [false, false, true, true]);
    // An X of 0 would put a counter, so the least X is 1.
    g.pick(ability(walker, 3));
    let d = g.current();
    let offered_x: Vec<_> = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .collect();
    assert_eq!(offered_x, [Opt::Number(1), Opt::Number(2), Opt::Number(3)]);
}

#[test]
fn a_loyalty_cost_can_put_counters_once_the_source_has_left() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bar = g.give(me, BAR.name, Zone::Battlefield);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    give_counters(&mut g, walker, CounterKind::Loyalty, 2);
    g.main(me);
    bar_it(&mut g, bar, walker);
    assert!(!offers(&mut g, ability(walker, 0)));
    g.s.move_object(&mut Sink::off(), bar, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(offers(&mut g, ability(walker, 0)), "the artifact has left");
}

#[test]
fn a_saga_creature_gets_no_lore_counter_as_the_main_phase_begins() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bar = g.give(me, BAR.name, Zone::Battlefield);
    let barred = g.give(me, SAGA.name, Zone::Battlefield);
    let free = g.give(me, SAGA.name, Zone::Battlefield);
    give_counters(&mut g, barred, CounterKind::Lore, 1);
    give_counters(&mut g, free, CounterKind::Lore, 2);
    g.main(me);
    bar_it(&mut g, bar, barred);
    crate::facade::saga::advance(&mut g.s, &g.t, &mut g.x.events, me).unwrap();
    assert_eq!(g.s.counters_of(barred, CounterKind::Lore), 1);
    assert_eq!(g.s.counters_of(free, CounterKind::Lore), 3);
    assert_eq!(g.s.triggers().len(), 1, "one chapter ability");
}

/// See CR 122.5: a counter that can't be put on the second permanent isn't removed from the first.
#[test]
fn a_counter_that_cant_be_put_is_not_moved() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bar = g.give(me, BAR.name, Zone::Battlefield);
    let giver = g.give(me, GIVER.name, Zone::Battlefield);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    give_counters(&mut g, giver, CounterKind::PlusOne, 1);
    give_counters(&mut g, walker, CounterKind::Loyalty, 1);
    g.main(me);
    bar_it(&mut g, bar, walker);
    g.pick(ability(giver, 0));
    g.pick_object(walker);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.counters_of(giver, CounterKind::PlusOne), 1);
    assert_eq!(g.s.counters_of(walker, CounterKind::PlusOne), 0);
}
