//! "If a source an opponent controls would deal damage to you or a permanent you control, prevent 1
//! of that damage" ([`vellum_card::Rewrite::Prevent`]), and two effects that each have the next
//! creature to enter do so as a copy of another ([`vellum_card::Rewrite::EnterAsCopyOf`]), whose
//! order its controller chooses. No implemented card says the first, and the second needs two spells
//! whose cards tell the effects apart.

use vellum_card::effect::build::{creature as a_creature, replace_until, target};
use vellum_card::phrases::damage_times;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, DamageMatch, Duration, Face, Filter, ManaCost, Objects, Players, Recipients,
    Replacement, TargetSpec, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static OF_YOURS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::EachOpponent),
    to: Some(Recipients::Both(
        Players::You,
        Objects::All {
            zone: CardZone::Battlefield,
            filter: Filter::Whose(&Players::You),
        },
    )),
    combat: None,
};
static BUCKLER: CardDef = card(
    "Test Buckler",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::prevents_some_damage(&OF_YOURS, 1),
    )])],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);
static SMALL: CardDef = card(
    "Test Small",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static BIG: CardDef = card(
    "Test Big",
    &[FREE.types(Types::CREATURE).power_toughness(5, 9)],
);
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(1, 1)],
);

static COPIES: Replacement = Replacement::next_enter_as_copies_of(&a_creature(), target());
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&replace_until(&COPIES, Duration::EndOfTurn))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &BUCKLER, &DOUBLER, &SMALL, &BIG, &PLAIN, &MIRROR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, BUCKLER.name),
    (1, DOUBLER.name),
    (2, SMALL.name),
    (2, BIG.name),
    (2, PLAIN.name),
    (2, MIRROR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Deals `amount` noncombat damage from `source` to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

#[test]
fn one_of_each_damage_of_an_opponents_source_is_prevented() {
    let mut g = game();
    let mine = g.give(g.me, SMALL.name, Zone::Battlefield);
    let theirs = g.give(g.them, BIG.name, Zone::Battlefield);
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    let to_mine = Recipient::Permanent(g.s.object_ref(mine));
    assert_eq!(deal(&mut g, theirs, me, 3), 2);
    assert_eq!(deal(&mut g, theirs, me, 1), 0);
    assert_eq!(deal(&mut g, theirs, to_mine, 3), 2);
    assert_eq!(deal(&mut g, mine, me, 3), 3, "your own source");
    let them = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, mine, them, 3), 3, "to an opponent");
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, me, 3), 1, "two permanents that say it");
}

/// Offered first, the prevention applies before the multiplier: 3 is 2 and then 4.
#[test]
fn the_prevention_is_ordered_with_a_multiplier() {
    let mut g = game();
    let theirs = g.give(g.them, BIG.name, Zone::Battlefield);
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    g.give(g.them, DOUBLER.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    assert_eq!(deal(&mut g, theirs, me, 3), 4);
}

/// Casts the one of `alike` that is offered, as like cards in a hand are offered once.
fn cast_one(g: &mut Game, alike: [Slot; 2]) -> Slot {
    let slot = (alike.into_iter().find(|&slot| g.offers_cast(slot))).expect("one is offered");
    g.pick(cast(slot));
    slot
}

#[test]
fn the_controller_orders_two_copies_and_both_are_used_up() {
    let mut g = game();
    let small = g.give(g.them, SMALL.name, Zone::Battlefield);
    let big = g.give(g.them, BIG.name, Zone::Battlefield);
    let mirrors = [(); 2].map(|()| g.give(g.me, MIRROR.name, Zone::Hand));
    let plains = [(); 2].map(|()| g.give(g.me, PLAIN.name, Zone::Hand));
    for original in [small, big] {
        cast_one(&mut g, mirrors);
        g.pick_object(original);
        g.pass_both();
    }
    let first = cast_one(&mut g, plains);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(small));
    assert_eq!(g.s.power(&g.t, first), 2);
    let second = cast_one(&mut g, plains);
    g.pass_both();
    assert_eq!(g.s.power(&g.t, second), 1);
}
