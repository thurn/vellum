//! A choice of costs in an activated ability ([`CostPart::OneOf`]): "{3}, {T} or {R}, {T}", and
//! "Remove a +1/+1 counter or a charge counter from a permanent you control". The activation is
//! offered where any alternative can be paid ([CR 118.3]): "A player can't pay a cost without having
//! the necessary resources to pay it fully."
//!
//! Implements: none. Exercises CR 118.3 and CR 601.2b.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::card::{ObjectAbility, Purpose};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Slot};

/// "{3}, {T} or {R}, {T}: You gain 1 life."
static SHARD: CardDef = card(
    "Test Shard",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{R}"))]),
            CostPart::TAP,
        ]))
        .effect(&gain_life(you(), 1))])],
);
/// "Remove a +1/+1 counter or a charge counter from a permanent you control: You gain 1 life."
static STORM: CardDef = card(
    "Test Storm",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Any,
            )]),
            Cost::of_parts(&[CostPart::remove_counter_from(
                CounterKind::Charge,
                Filter::Any,
            )]),
        ])]))
        .effect(&gain_life(you(), 1))])],
);
static COLORLESS: CardDef = card(
    "Test Colorless Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
static RED: CardDef = card(
    "Test Red Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

static CARDS: CardTable = CardTable::new(&[&SHARD, &STORM, &COLORLESS, &RED]);
const DECK: &Decklist = &[
    (12, COLORLESS.name),
    (12, RED.name),
    (2, SHARD.name),
    (2, STORM.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    index_of(&d, activate(slot)).is_some()
}

/// Answers every question of the activation with its first answer, and resolves the ability.
fn finish(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
}

#[test]
fn the_dearer_alternative_is_offered_where_only_it_can_be_paid() {
    let mut g = game();
    let shard = g.give(g.me, SHARD.name, Zone::Battlefield);
    let lands = [(); 3].map(|()| g.give(g.me, COLORLESS.name, Zone::Battlefield));
    assert!(offered(&mut g, shard));
    g.pick(activate(shard));
    finish(&mut g);
    assert!(lands.into_iter().all(|land| g.s.object(land).is_tapped()));
    assert!(g.s.object(shard).is_tapped());
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn neither_alternative_is_offered_without_its_mana() {
    let mut g = game();
    let shard = g.give(g.me, SHARD.name, Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.me, COLORLESS.name, Zone::Battlefield);
    }
    assert!(!offered(&mut g, shard), "two colorless mana pay neither");
    g.give(g.me, RED.name, Zone::Battlefield);
    assert!(offered(&mut g, shard));
}

#[test]
fn with_mana_for_both_the_player_chooses_and_pays_one() {
    for (choice, tapped) in [(0, 3), (1, 1)] {
        let mut g = game();
        let shard = g.give(g.me, SHARD.name, Zone::Battlefield);
        let lands = [(); 3].map(|()| g.give(g.me, RED.name, Zone::Battlefield));
        g.pick(activate(shard));
        assert_eq!(g.current().prompt.purpose, Purpose::CostChoice);
        g.choose(Choice(choice));
        finish(&mut g);
        let paid = lands
            .into_iter()
            .filter(|&land| g.s.object(land).is_tapped());
        assert_eq!(paid.count(), tapped);
        assert!(g.s.object(shard).is_tapped());
        assert_eq!(g.s.player(g.me).life(), 21);
    }
}

#[test]
fn a_counter_of_either_kind_pays() {
    for kind in [CounterKind::PlusOne, CounterKind::Charge] {
        let mut g = game();
        let storm = g.give(g.me, STORM.name, Zone::Battlefield);
        let holder = g.give(g.me, COLORLESS.name, Zone::Battlefield);
        let theirs = g.give(g.them, COLORLESS.name, Zone::Battlefield);
        g.s.board().set_counters(theirs, kind, 1).unwrap();
        assert!(!offered(&mut g, storm), "only another player has a counter");
        g.s.board().set_counters(holder, kind, 1).unwrap();
        g.pick(activate(storm));
        finish(&mut g);
        assert_eq!(u32::from(g.s.counters_of(holder, kind)), 0);
        assert_eq!(u32::from(g.s.counters_of(theirs, kind)), 1);
        assert_eq!(g.s.player(g.me).life(), 21);
    }
}

/// "Pay {3} or remove a counter from this permanent" inside `CostPart::OneOf` asks which kind
/// when the source holds two kinds of counters, and removes only the chosen kind.
#[test]
fn removing_any_counter_in_a_choice_asks_which_kind_when_several_exist() {
    static ANY_OR_MANA: CardDef = card(
        "Test Any Or Mana",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::OneOf(&[
                Cost::mana(mana("{3}")),
                Cost::of_parts(&[CostPart::remove_any()]),
            ])]))
            .effect(&gain_life(you(), 1))])],
    );
    static TABLE: CardTable = CardTable::new(&[&ANY_OR_MANA, &COLORLESS]);
    const DECK: &Decklist = &[(12, COLORLESS.name), (2, ANY_OR_MANA.name)];
    let mut g = Game::with(&TABLE, DECK, Profile::EXACT);
    let source = g.give(g.me, ANY_OR_MANA.name, Zone::Battlefield);
    assert!(!offered(&mut g, source), "no mana and no counters");
    g.s.board()
        .set_counters(source, CounterKind::Charge, 1)
        .unwrap();
    g.s.board()
        .set_counters(source, CounterKind::Oil, 1)
        .unwrap();
    assert!(offered(&mut g, source));
    g.pick(activate(source));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterKind);
    assert_eq!(d.len(), 2);
    g.choose(Choice(1));
    finish(&mut g);
    let left = u32::from(g.s.counters_of(source, CounterKind::Charge))
        + u32::from(g.s.counters_of(source, CounterKind::Oil));
    assert_eq!(left, 1);
    assert_eq!(g.s.player(g.me).life(), 21);
}
