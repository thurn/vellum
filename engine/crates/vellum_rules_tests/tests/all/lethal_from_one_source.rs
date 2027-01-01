//! A creature that lethal damage destroys only once a single source dealt it
//! ([`PermanentRule::LethalDamageFromOneSource`]): "This creature can't be destroyed by lethal damage
//! unless lethal damage dealt by a single source is marked on it."

use vellum_card::effect::build::{destroy, target};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, Face, Governed, Keywords, ManaCost, Objects, PermanentRule, Players,
    RuleChange, TargetSpec, Types, When,
};

use super::LAND;
use super::stacks::put_token_stack_on_battlefield;
use crate::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Large, Profile, Scratch, Seat, State};
use vellum_kernel::format::Format;

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
static ENFORCER: CardDef = card(
    "Test Enforcer",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::This,
                rule: PermanentRule::LethalDamageFromOneSource,
            },
            when: When::AsUsual,
        })])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static ADDER: CardDef = card(
    "Test Adder",
    &[FREE
        .types(Types::CREATURE)
        .keywords(Keywords::DEATHTOUCH)
        .power_toughness(1, 1)],
);
static MURDER: CardDef = card(
    "Test Murder",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &ENFORCER, &BEAR, &ADDER, &MURDER]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (1, ENFORCER.name),
    (3, BEAR.name),
    (1, ADDER.name),
    (1, MURDER.name),
];

/// My creature with the ability, and two of theirs.
fn game() -> (Game, Slot, [Slot; 2]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let enforcer = g.give(g.me, ENFORCER.name, Zone::Battlefield);
    let bears = [(); 2].map(|()| g.give(g.them, BEAR.name, Zone::Battlefield));
    (g, enforcer, bears)
}

/// Has `source` deal `amount` to `to`, and says whether `to` is still there once state-based actions
/// were checked.
fn survives(g: &mut Game, source: Slot, to: Slot, amount: u8) -> bool {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, on) = (g.s.object_ref(source), g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(on), amount, false)
        .unwrap();
    crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.is_current(on)
}

#[test]
fn the_damage_of_one_source_adds_up_and_that_of_two_does_not() {
    let (mut g, enforcer, [one, other]) = game();
    assert!(survives(&mut g, one, enforcer, 3));
    assert!(survives(&mut g, other, enforcer, 3));
    assert_eq!(g.s.object(enforcer).damage(), 6);
    assert!(!survives(&mut g, one, enforcer, 1));
}

/// A creature without the ability dies of the same damage, and one with it of 4 from one source.
#[test]
fn enough_damage_of_one_source_destroys_it_at_once() {
    let (mut g, enforcer, [one, other]) = game();
    assert!(survives(&mut g, enforcer, one, 1));
    assert!(!survives(&mut g, other, one, 1));
    assert!(!survives(&mut g, other, enforcer, 4));
}

#[test]
fn deathtouch_and_a_spell_destroy_it_all_the_same() {
    let (mut g, enforcer, _) = game();
    let adder = g.give(g.them, ADDER.name, Zone::Battlefield);
    assert!(!survives(&mut g, adder, enforcer, 1));

    let (mut g, enforcer, _) = game();
    let murder = g.give(g.me, MURDER.name, Zone::Hand);
    g.pick(cast(murder));
    g.pick_object(enforcer);
    g.pass_both();
    assert_eq!(g.s.object(enforcer).zone(), Zone::Graveyard);
}

/// The creature that came back is another source (see CR 400.7).
#[test]
fn a_source_that_left_and_came_back_is_counted_apart() {
    let (mut g, enforcer, [one, _]) = game();
    assert!(survives(&mut g, one, enforcer, 3));
    for to in [Zone::Exile, Zone::Battlefield] {
        (g.s.move_object(&mut Sink::off(), one, to, Place::Top)).unwrap();
    }
    assert!(survives(&mut g, one, enforcer, 3));
    assert!(!survives(&mut g, one, enforcer, 1));
}

/// Damage removed from it, as it regenerates or in a cleanup step, no longer counts.
#[test]
fn removed_damage_is_forgotten_with_what_dealt_it() {
    let (mut g, enforcer, [one, _]) = game();
    for remove in [0, 1] {
        assert!(survives(&mut g, one, enforcer, 3));
        assert_eq!(g.s.most_marked_by_one(enforcer), 3);
        if remove == 0 {
            let permanent = g.s.permanent_at(enforcer).unwrap();
            g.s.remove_damage(permanent);
        } else {
            g.s.clear_damage();
        }
        assert_eq!(g.s.most_marked_by_one(enforcer), 0);
    }
}

/// Five tokens that take turns to deal 1 damage have each dealt 4 only after the fourth round has
/// begun.
#[test]
fn a_token_of_a_stack_adds_up_its_own_damage() {
    for (times, there) in [(4, true), (15, true), (16, false)] {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        let mut s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
        let mut x = Scratch::<Large>::new();
        let enforcer = put_token_stack_on_battlefield(&t, &mut s, Seat::P0, &ENFORCER, 1);
        let bears = put_token_stack_on_battlefield(&t, &mut s, Seat::P1, &BEAR, 5);
        crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();
        let (source, on) = (s.object_ref(bears), s.object_ref(enforcer));
        for _ in 0..times {
            let mut game = crate::facade::game::Game::new(&mut s, &t, &mut x.events);
            let to = Recipient::Permanent(on);
            crate::facade::combat::damage::deal(&mut game, source, to, 1u8.into(), false).unwrap();
        }
        crate::facade::sba::check(&mut s, &t, &mut x.events).unwrap();
        assert_eq!(s.is_current(on), there, "{times} times");
    }
}
