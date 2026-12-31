//! Act triggers on a player's library: "whenever you scry", "whenever you surveil" and
//! "whenever an opponent searches their library" (CR 701.22, CR 701.25, CR 701.23).
//!
//! A seer gains its controller 10 life for each scry or surveil they perform, and an archivist
//! gains its controller 100 life for each search an opponent makes of their own library, so a
//! life total counts the acts.

use vellum_card::effect::build::{lose_life, scry, search, search_zones, surveil, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Effect, Face, Filter, Found,
    ObjectAbility, Objects, Players, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// A free sorcery with `abilities`.
const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

/// "Whenever you scry or surveil, you gain 10 life."
static SEER: CardDef = card(
    "Test Seer",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::scries_or_surveils(Players::You))
                .effect(&vellum_card::effect::build::gain_life(you(), 10)),
        ]),
);

/// Archivist of Oghma's shape: "Whenever an opponent searches their library, you gain 100
/// life."
static ARCHIVIST: CardDef = card(
    "Test Archivist",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::searches_library(Players::EachOpponent))
                .effect(&vellum_card::effect::build::gain_life(you(), 100)),
        ]),
);

/// Font of Agonies's shape: "Whenever you pay life, put that many charge counters on this."
static FONT: CardDef = card(
    "Test Font",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::pays_life(Players::You)).effect(&Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::Charge,
                count: Amount::Carried,
            }),
        ]),
);
/// "Pay 3 life: You lose 2 life." and "Pay 0 life: You lose 2 life."
static PACT: CardDef = card(
    "Test Pact",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::of(vellum_card::ManaCost::NONE, &[CostPart::Life(3)]))
                .effect(&lose_life(you(), 2)),
            Ability::activated(Cost::of(vellum_card::ManaCost::NONE, &[CostPart::Life(0)]))
                .effect(&lose_life(you(), 2)),
        ]),
);

static SCRY_0: CardDef = card(
    "Test Scry 0",
    &sorcery(&[Ability::spell().effect(&scry(you(), 0))]),
);
static SCRY_2: CardDef = card(
    "Test Scry 2",
    &sorcery(&[Ability::spell().effect(&scry(you(), 2))]),
);
static SURVEIL_0: CardDef = card(
    "Test Surveil 0",
    &sorcery(&[Ability::spell().effect(&surveil(you(), 0))]),
);
static SURVEIL_2: CardDef = card(
    "Test Surveil 2",
    &sorcery(&[Ability::spell().effect(&surveil(you(), 2))]),
);
/// "Search your library for a card, put it into your hand, then shuffle."
static TUTOR: CardDef = card(
    "Test Tutor",
    &sorcery(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))]),
);
/// "Search an opponent's library for any number of enchantment cards and exile them": a
/// search of another player's library.
static RIFLE: CardDef = card(
    "Test Rifle",
    &sorcery(&[Ability::spell().effect(&search_zones(
        you(),
        &Players::EachOpponent,
        &[Zone::Library],
        Filter::Types(Types::ENCHANTMENT),
        Found::Exile,
    ))]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SEER, &ARCHIVIST, &SCRY_0, &SCRY_2, &SURVEIL_0, &SURVEIL_2, &TUTOR, &RIFLE,
]);

static LIFE_CARDS: CardTable = CardTable::new(&[&LAND, &FONT, &PACT]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Seer"),
    (1, "Test Archivist"),
    (2, "Test Scry 0"),
    (2, "Test Scry 2"),
    (1, "Test Surveil 0"),
    (2, "Test Surveil 2"),
    (2, "Test Tutor"),
    (1, "Test Rifle"),
];

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// `player` casts `name` from their library, and every question that follows is answered with
/// its first choice until the stack is empty.
fn resolve(g: &mut Game, player: Seat, name: &str) {
    g.main(player);
    let spell = g.give(player, name, Zone::Hand);
    resolve_from_hand(g, spell);
}

/// The active player casts `spell` from their hand, and every question that follows is
/// answered with its first choice until the stack is empty.
fn resolve_from_hand(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
}

/// Moves every card left in `player`'s library to exile.
fn empty_library(g: &mut Game, player: Seat) {
    for slot in crate::fixture_slots(g.s.zone(ZoneKey::Of(player, Zone::Library))) {
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            Zone::Exile,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    }
}

/// A game with a seer on `me`'s battlefield and an archivist on `them`'s.
fn watched() -> (Game, Seat, Seat) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, SEER.name, Zone::Battlefield);
    g.give(them, ARCHIVIST.name, Zone::Battlefield);
    (g, me, them)
}

#[test]
fn scry_zero_is_no_scry() {
    let (mut g, me, _) = watched();
    let before = life(&g, me);
    resolve(&mut g, me, SCRY_0.name);
    assert_eq!(life(&g, me), before);
}

#[test]
fn a_scry_triggers_once_however_many_cards() {
    let (mut g, me, _) = watched();
    let before = life(&g, me);
    resolve(&mut g, me, SCRY_2.name);
    assert_eq!(life(&g, me), before + 10);
}

#[test]
fn a_scry_of_an_empty_library_triggers() {
    let (mut g, me, _) = watched();
    let spell = g.give(me, SCRY_2.name, Zone::Hand);
    empty_library(&mut g, me);
    let before = life(&g, me);
    resolve_from_hand(&mut g, spell);
    assert_eq!(life(&g, me), before + 10);
}

#[test]
fn surveil_zero_is_no_surveil() {
    let (mut g, me, _) = watched();
    let before = life(&g, me);
    resolve(&mut g, me, SURVEIL_0.name);
    assert_eq!(life(&g, me), before);
}

#[test]
fn a_surveil_triggers_once_even_of_an_empty_library() {
    let (mut g, me, _) = watched();
    let before = life(&g, me);
    resolve(&mut g, me, SURVEIL_2.name);
    assert_eq!(life(&g, me), before + 10);
    let spell = g.give(me, SURVEIL_2.name, Zone::Hand);
    empty_library(&mut g, me);
    resolve_from_hand(&mut g, spell);
    assert_eq!(life(&g, me), before + 20);
}

#[test]
fn an_opponents_scry_is_not_yours() {
    let (mut g, _, them) = watched();
    let before = life(&g, them);
    resolve(&mut g, them, SCRY_2.name);
    assert_eq!(life(&g, them), before);
}

#[test]
fn an_opponent_searching_their_library_triggers() {
    let (mut g, me, them) = watched();
    let before = life(&g, them);
    resolve(&mut g, me, TUTOR.name);
    assert_eq!(life(&g, them), before + 100);
}

#[test]
fn your_own_search_is_not_an_opponents() {
    let (mut g, _, them) = watched();
    let before = life(&g, them);
    resolve(&mut g, them, TUTOR.name);
    assert_eq!(life(&g, them), before);
}

#[test]
fn searching_an_opponents_library_triggers_nothing() {
    let (mut g, me, them) = watched();
    let before = life(&g, them);
    resolve(&mut g, me, RIFLE.name);
    assert_eq!(life(&g, them), before);
}

#[test]
fn a_search_that_finds_nothing_triggers() {
    let (mut g, me, them) = watched();
    // The tutor in hand, then nothing left to find.
    g.main(me);
    let tutor = g.give(me, TUTOR.name, Zone::Hand);
    empty_library(&mut g, me);
    let before = life(&g, them);
    resolve_from_hand(&mut g, tutor);
    assert_eq!(life(&g, them), before + 100);
}

/// Each payment triggers once with the life paid (see CR 119.4). Life lost to the effect is not
/// paid, 0 life is no payment, and another player's payment is not "you".
#[test]
fn paying_life_carries_how_much_was_paid() {
    let deck: &Decklist = &[(36, "Test Land"), (2, "Test Font"), (2, "Test Pact")];
    let mut g = Game::with(&LIFE_CARDS, deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, FONT.name, Zone::Battlefield);
    let theirs = g.give(them, FONT.name, Zone::Battlefield);
    let pact = g.give(me, PACT.name, Zone::Battlefield);
    g.main(me);
    for (ability, life_left, counters) in [(0, 15, 3), (1, 13, 3), (0, 8, 6)] {
        g.pick(Opt::Activate {
            slot: pact,
            ability: ObjectAbility::own(ability),
        });
        while !g.s.stack().is_empty() {
            g.pass_both();
        }
        assert_eq!(life(&g, me), life_left);
        assert_eq!(g.s.counters_of(mine, CounterKind::Charge), counters);
        assert_eq!(g.s.counters_of(theirs, CounterKind::Charge), 0);
    }
}

mod without_tap;
