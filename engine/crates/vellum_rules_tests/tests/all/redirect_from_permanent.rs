//! Damage to one permanent that is dealt to another instead (CR 614.9): the next few to the
//! permanent with the ability ([`vellum_card::Rewrite::RedirectNext`]), and all of it from a chosen
//! source to a target, which the permanent with the ability is dealt
//! ([`vellum_card::Rewrite::RedirectAllFrom`]), and all of it to the permanent with the ability
//! ([`vellum_card::Rewrite::DealtTo`]).

use vellum_card::effect::build::{
    creature as a_creature, redirect_all_from_chosen_source, redirect_next_from_this, target, this,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, DamageMatch, Duration, Effect, Face, Filter, ManaCost,
    ObjectAbility, Objects, Recipients, Rewrite, TargetSpec, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

const CREATURE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
}
.types(Types::CREATURE)
.power_toughness(1, 9);

/// "{0}: The next 1 damage that would be dealt to this creature this turn is dealt to target
/// creature instead."
static MARTYR: CardDef = card(
    "Test Martyr",
    &[CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&redirect_next_from_this(1, target()))])],
);
/// "{0}: All damage that would be dealt to target creature this turn by a source of your choice is
/// dealt to this creature instead."
static WARDEN: CardDef = card(
    "Test Warden",
    &[CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&redirect_all_from_chosen_source(target(), this()))])],
);
/// "{0}: All damage that would be dealt to this creature this turn is dealt to target creature
/// instead."
static ZEALOT: CardDef = card(
    "Test Zealot",
    &[CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(this())),
                combat: None,
            },
            rewrite: Rewrite::DealtTo(target()),
            duration: Duration::EndOfTurn,
        })])],
);
static BIG: CardDef = card("Test Big", &[CREATURE]);
/// What deals the damage. A prompt offers one of two creatures that nothing tells apart, so it is
/// another card than the target.
static SOURCE: CardDef = card("Test Source", &[CREATURE.power_toughness(2, 9)]);
/// "Deals 2 damage to each creature."
static QUAKE: CardDef = card(
    "Test Quake",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::SORCERY)
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::All {
            zone: CardZone::Battlefield,
            filter: a_creature(),
        }),
        amount: Amount::Fixed(2),
    })])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &MARTYR, &WARDEN, &ZEALOT, &BIG, &SOURCE, &QUAKE]);
const DECK: &Decklist = &[
    (28, LAND.name),
    (3, MARTYR.name),
    (2, WARDEN.name),
    (2, ZEALOT.name),
    (3, BIG.name),
    (1, SOURCE.name),
    (1, QUAKE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts a creature `name` of P0's onto the battlefield.
fn mine(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, Zone::Battlefield)
}

/// Activates the ability of `slot` with the target `at` and passes until it resolves.
fn activate(g: &mut Game, slot: Slot, at: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(at);
    g.pass_both();
}

/// Deals `amount` noncombat damage from `source` to `to`.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let to = Recipient::Permanent(g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
}

fn damage<const N: usize>(g: &Game, slots: [Slot; N]) -> [i64; N] {
    slots.map(|slot| i64::from(g.s.object(slot).damage()))
}

/// Only damage to the creature whose ability it was is redirected, not that to another of the same
/// name under the same control.
#[test]
fn the_next_damage_to_this_creature_alone_is_redirected() {
    let mut g = game();
    let (martyr, twin) = (mine(&mut g, MARTYR.name), mine(&mut g, MARTYR.name));
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let target = g.give(g.them, BIG.name, Zone::Battlefield);
    activate(&mut g, martyr, target);
    deal(&mut g, source, twin, 3);
    assert_eq!(damage(&g, [martyr, twin, target]), [0, 3, 0]);
    deal(&mut g, source, martyr, 3);
    assert_eq!(damage(&g, [martyr, twin, target]), [2, 3, 1]);
    assert!(!g.s.has_damage_effects(), "it is used up");
}

#[test]
fn two_activations_redirect_one_damage_each() {
    let mut g = game();
    let martyr = mine(&mut g, MARTYR.name);
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let target = g.give(g.them, BIG.name, Zone::Battlefield);
    activate(&mut g, martyr, target);
    activate(&mut g, martyr, target);
    deal(&mut g, source, martyr, 3);
    assert_eq!(damage(&g, [martyr, target]), [1, 2]);
}

/// The permanent that comes back is a new object (see CR 400.7), whose damage is its own.
#[test]
fn nothing_is_redirected_from_a_creature_that_left_and_came_back() {
    let mut g = game();
    let martyr = mine(&mut g, MARTYR.name);
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let target = g.give(g.them, BIG.name, Zone::Battlefield);
    activate(&mut g, martyr, target);
    for zone in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), martyr, zone, Place::Top)
            .unwrap();
    }
    deal(&mut g, source, martyr, 2);
    assert_eq!(damage(&g, [martyr, target]), [2, 0]);
}

/// While the new recipient is gone the damage is dealt as it would have been.
#[test]
fn a_target_that_left_is_dealt_nothing() {
    let mut g = game();
    let martyr = mine(&mut g, MARTYR.name);
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let target = g.give(g.them, BIG.name, Zone::Battlefield);
    activate(&mut g, martyr, target);
    g.s.move_object(&mut Sink::off(), target, Zone::Graveyard, Place::Top)
        .unwrap();
    deal(&mut g, source, martyr, 2);
    assert_eq!(damage(&g, [martyr]), [2]);
}

/// See CR 614.5: each of two redirections to each other's creature applies once to the damage, which
/// is dealt where it began.
#[test]
fn two_redirections_in_a_loop_each_apply_once() {
    let mut g = game();
    let (one, two) = (mine(&mut g, MARTYR.name), mine(&mut g, MARTYR.name));
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    activate(&mut g, one, two);
    activate(&mut g, two, one);
    deal(&mut g, source, one, 1);
    assert_eq!(damage(&g, [one, two]), [1, 0]);
    assert!(!g.s.has_damage_effects(), "both are used up");
}

/// Several creatures are dealt damage at once, and only the target's is redirected.
#[test]
fn all_damage_of_the_chosen_source_to_the_target_alone_is_dealt_to_this_creature() {
    let mut g = game();
    let warden = mine(&mut g, WARDEN.name);
    let (target, bystander) = (mine(&mut g, BIG.name), mine(&mut g, BIG.name));
    let other = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let quake = g.give(g.me, QUAKE.name, Zone::Hand);
    g.pick(cast(quake));
    activate(&mut g, warden, target);
    g.pick_object(quake);
    deal(&mut g, other, target, 1);
    assert_eq!(damage(&g, [warden, target, bystander]), [0, 1, 0]);
    g.pass_both();
    assert_eq!(damage(&g, [warden, target, bystander]), [4, 1, 2]);
}

#[test]
fn damage_to_a_creature_that_targeted_itself_stays_as_it_is() {
    let mut g = game();
    let (warden, martyr) = (mine(&mut g, WARDEN.name), mine(&mut g, MARTYR.name));
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    activate(&mut g, warden, warden);
    g.pick_object(source);
    activate(&mut g, martyr, martyr);
    deal(&mut g, source, warden, 3);
    deal(&mut g, source, martyr, 3);
    assert_eq!(damage(&g, [warden, martyr]), [3, 3]);
}

/// The ability resolves without its source (see CR 614.9): nothing is asked and nothing begins.
#[test]
fn a_creature_that_left_before_its_ability_resolved_starts_nothing() {
    for name in [MARTYR.name, WARDEN.name, ZEALOT.name] {
        let mut g = game();
        let this = mine(&mut g, name);
        let target = mine(&mut g, BIG.name);
        g.pick(Opt::Activate {
            slot: this,
            ability: ObjectAbility::own(0),
        });
        g.pick_object(target);
        for zone in [Zone::Exile, Zone::Battlefield] {
            g.s.move_object(&mut Sink::off(), this, zone, Place::Top)
                .unwrap();
        }
        g.pass_both();
        assert!(!g.s.has_damage_effects(), "{name}");
    }
}

/// Every damage event of the turn is redirected, from any source, and only that to the creature whose
/// ability it was. The effect ends with the turn.
#[test]
fn all_damage_to_this_creature_alone_is_redirected_until_the_turn_ends() {
    let mut g = game();
    let (zealot, twin) = (mine(&mut g, ZEALOT.name), mine(&mut g, ZEALOT.name));
    let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
    let target = g.give(g.them, BIG.name, Zone::Battlefield);
    activate(&mut g, zealot, target);
    deal(&mut g, source, zealot, 3);
    deal(&mut g, source, twin, 1);
    deal(&mut g, twin, zealot, 2);
    assert_eq!(damage(&g, [zealot, twin, target]), [0, 1, 5]);
    // Nobody attacks, blocks or casts anything: the first option is always to do nothing.
    let active = g.s.turn().active();
    while g.s.turn().active() == active {
        g.decide();
        if g.s.turn().active() == active {
            g.choose(Choice(0));
        }
    }
    deal(&mut g, source, zealot, 2);
    assert_eq!(damage(&g, [zealot, target]), [2, 0]);
}

/// The new recipient left, so the damage is dealt as it would have been (see CR 614.9), and a
/// creature that came back is a new object (see CR 400.7), whose damage is its own.
#[test]
fn all_damage_stays_when_the_target_or_this_creature_left() {
    for leaves_first in [true, false] {
        let mut g = game();
        let zealot = mine(&mut g, ZEALOT.name);
        let source = g.give(g.them, SOURCE.name, Zone::Battlefield);
        let target = g.give(g.them, BIG.name, Zone::Battlefield);
        activate(&mut g, zealot, target);
        let left = if leaves_first { zealot } else { target };
        for zone in [Zone::Exile, Zone::Battlefield] {
            g.s.move_object(&mut Sink::off(), left, zone, Place::Top)
                .unwrap();
        }
        deal(&mut g, source, zealot, 2);
        assert_eq!(damage(&g, [zealot, target]), [2, 0]);
    }
}
