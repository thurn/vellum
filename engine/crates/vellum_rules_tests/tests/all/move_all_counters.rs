//! "Move all counters from target creature onto another target creature"
//! ([`KeywordEffect::MoveAllCounters`], [CR 122.5]): "If either of these actions isn’t possible,
//! it’s not possible to move a counter, and no counter is removed from or put onto anything."
//!
//! [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225

use vellum_card::effect::build::{nth_target, permanents, target};
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{Governed, ManaCost, RuleChange, When, card};
use vellum_card::{Effect, Filter, KeywordEffect, PermanentRule, Replacement, Rewrite, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

const fn creature(power: i8, toughness: i8, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static TRANSFER: CardDef = card(
    "Test Transfer",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&Effect::Keyword(&KeywordEffect::MoveAllCounters {
                from: target(),
                to: nth_target(1),
            }))],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
static GIANT: CardDef = card("Test Giant", &[creature(5, 5, &[])]);
/// "Creatures can't have -1/-1 counters put on them."
static BAR: CardDef = card(
    "Test Bar",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: permanents(Filter::Types(Types::CREATURE)),
            rule: PermanentRule::CantGetCounters(CounterKind::MinusOne),
        },
        when: When::AsUsual,
    })])],
);
/// "If one or more +1/+1 counters would be put on a creature you control, that many plus one
/// +1/+1 counters are put on it instead."
static SCALES: CardDef = card(
    "Test Scales",
    &[enchantment(&[Ability::replacing(
        &Replacement::counters_put(
            &creature_you_control(),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        ),
    )])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TRANSFER, &OGRE, &GIANT, &BAR, &SCALES]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, TRANSFER.name),
    (2, OGRE.name),
    (2, GIANT.name),
    (1, BAR.name),
    (1, SCALES.name),
];

/// The kinds of counter that these tests move.
const KINDS: [CounterKind; 4] = [
    CounterKind::PlusOne,
    CounterKind::MinusOne,
    CounterKind::Flying,
    CounterKind::Charge,
];

fn counters(g: &Game, slot: Slot) -> [u8; 4] {
    KINDS.map(|kind| g.s.counters_of(slot, kind))
}

/// The starting player casts Test Transfer from their Ogre, which has `counters` of each of
/// [`KINDS`], onto their Giant, with `others` on their battlefield. `before` runs once the spell is
/// on the stack. Returns the game after it resolves, with both creatures.
fn transfer(
    numbers: [u8; 4],
    others: &[&str],
    before: impl FnOnce(&mut Game, Slot, Slot),
) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in others {
        g.give(g.me, name, Zone::Battlefield);
    }
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let giant = g.give(g.me, GIANT.name, Zone::Battlefield);
    for (kind, n) in KINDS.into_iter().zip(numbers) {
        g.s.board().set_counters(ogre, kind, n).unwrap();
    }
    let spell = g.give(g.me, TRANSFER.name, Zone::Hand);
    g.current();
    g.pick(cast(spell));
    for creature in [ogre, giant] {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(creature);
        }
    }
    assert_eq!(g.s.stack().len(), 1);
    before(&mut g, ogre, giant);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    (g, ogre, giant)
}

fn unchanged(_: &mut Game, _: Slot, _: Slot) {}

/// Puts the permanent in `slot` into its owner's hand, so that it is no target of the spell.
fn leave(g: &mut Game, slot: Slot) {
    (g.s)
        .move_object(&mut Sink::off(), slot, Zone::Hand, Place::Top)
        .unwrap();
}

#[test]
fn every_counter_of_every_kind_moves() {
    let (g, ogre, giant) = transfer([2, 0, 1, 3], &[], unchanged);
    assert_eq!(counters(&g, ogre), [0; 4]);
    assert_eq!(counters(&g, giant), [2, 0, 1, 3]);
    assert_eq!(g.s.derived(giant).toughness, 7);
}

#[test]
fn a_creature_with_no_counters_gives_none() {
    let (g, ogre, giant) = transfer([0; 4], &[], unchanged);
    assert_eq!(counters(&g, ogre), [0; 4]);
    assert_eq!(counters(&g, giant), [0; 4]);
}

/// The -1/-1 counters are lethal to the creature they arrive on.
#[test]
fn the_creature_that_gets_the_counters_may_die() {
    let (mut g, ogre, giant) = transfer([0, 2, 0, 0], &[], |g, _, giant| {
        g.s.board()
            .set_counters(giant, CounterKind::MinusOne, 3)
            .unwrap();
    });
    g.decide();
    assert_eq!(g.s.object(giant).zone(), Zone::Graveyard);
    assert_eq!(g.s.derived(ogre).toughness, 3);
}

/// With either target gone, no counter is removed or put (see CR 608.2b).
#[test]
fn an_illegal_target_leaves_the_counters_where_they_are() {
    let (g, ogre, _) = transfer([2, 0, 1, 0], &[], |g, _, giant| leave(g, giant));
    assert_eq!(counters(&g, ogre), [2, 0, 1, 0]);
    let (g, _, giant) = transfer([2, 0, 1, 0], &[], |g, ogre, _| leave(g, ogre));
    assert_eq!(counters(&g, giant), [0; 4]);
}

#[test]
fn a_kind_that_the_second_creature_cant_have_stays() {
    let (g, ogre, giant) = transfer([0, 1, 1, 0], &[BAR.name], unchanged);
    assert_eq!(counters(&g, ogre), [0, 1, 0, 0]);
    assert_eq!(counters(&g, giant), [0, 0, 1, 0]);
}

/// Moving a counter puts it on the second creature, so a replacement of what is put applies, once
/// to all the counters of the kind.
#[test]
fn an_effect_that_puts_more_counters_applies() {
    let (g, ogre, giant) = transfer([2, 0, 0, 0], &[SCALES.name], unchanged);
    assert_eq!(counters(&g, ogre), [0; 4]);
    assert_eq!(counters(&g, giant), [3, 0, 0, 0]);
}

static TRANSFER_PLUS_ONE: CardDef = card(
    "Test Transfer Plus One",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&vellum_card::effect::build::sequence(&[
                Effect::Keyword(&KeywordEffect::MoveAllCountersOfKind {
                    from: target(),
                    to: nth_target(1),
                    kind: CounterKind::PlusOne,
                }),
                Effect::If {
                    condition: vellum_card::Condition::Did,
                    then: &vellum_card::effect::build::sequence(&[
                        Effect::GainLife {
                            player: Players::You,
                            amount: vellum_card::Amount::ThatMany,
                        },
                        vellum_card::effect::build::draw(Players::You, 1),
                    ]),
                    otherwise: None,
                },
            ]))],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);

static KIND_CARDS: CardTable = CardTable::new(&[&LAND, &TRANSFER_PLUS_ONE, &OGRE, &GIANT]);

#[test]
fn move_all_of_kind_moves_only_matching_and_counts_actual_moves() {
    let mut g = Game::with(
        &KIND_CARDS,
        &[
            (24, LAND.name),
            (4, OGRE.name),
            (4, GIANT.name),
            (4, TRANSFER_PLUS_ONE.name),
        ],
        Profile::EXACT,
    );
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    g.s.board()
        .set_counters(ogre, CounterKind::PlusOne, 3)
        .unwrap();
    g.s.board()
        .set_counters(ogre, CounterKind::Charge, 2)
        .unwrap();
    let hand_before =
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count();
    let spell = g.give(g.me, TRANSFER_PLUS_ONE.name, Zone::Hand);
    g.current();
    g.pick(cast(spell));
    for creature in [ogre, giant] {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(creature);
        }
    }
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(counters(&g, ogre), [0, 0, 0, 2]);
    assert_eq!(counters(&g, giant), [3, 0, 0, 0]);
    assert_eq!(g.s.player(g.me).life(), 23);
    assert_eq!(
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count(),
        hand_before + 1
    );
}

#[test]
fn move_all_of_kind_zero_and_leaving_target_do_not_gain_life_or_draw() {
    let mut g = Game::with(
        &KIND_CARDS,
        &[
            (24, LAND.name),
            (4, OGRE.name),
            (4, GIANT.name),
            (4, TRANSFER_PLUS_ONE.name),
        ],
        Profile::EXACT,
    );
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    g.s.board()
        .set_counters(ogre, CounterKind::Charge, 2)
        .unwrap();
    let hand_before =
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count();
    let spell = g.give(g.me, TRANSFER_PLUS_ONE.name, Zone::Hand);
    g.current();
    g.pick(cast(spell));
    for creature in [ogre, giant] {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(creature);
        }
    }
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(counters(&g, ogre), [0, 0, 0, 2]);
    assert_eq!(counters(&g, giant), [0; 4]);
    assert_eq!(g.s.player(g.me).life(), 20);
    assert_eq!(
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count(),
        hand_before
    );

    // Now give +1/+1 counters and have destination leave before resolution.
    let mut g = Game::with(
        &KIND_CARDS,
        &[
            (24, LAND.name),
            (4, OGRE.name),
            (4, GIANT.name),
            (4, TRANSFER_PLUS_ONE.name),
        ],
        Profile::EXACT,
    );
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    g.s.board()
        .set_counters(ogre, CounterKind::PlusOne, 2)
        .unwrap();
    g.s.board()
        .set_counters(ogre, CounterKind::Charge, 2)
        .unwrap();
    let hand_before =
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count();
    let spell2 = g.give(g.me, TRANSFER_PLUS_ONE.name, Zone::Hand);
    g.current();
    g.pick(cast(spell2));
    for creature in [ogre, giant] {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(creature);
        }
    }
    assert_eq!(g.s.stack().len(), 1);
    leave(&mut g, giant);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(counters(&g, ogre), [2, 0, 0, 2]);
    assert_eq!(g.s.player(g.me).life(), 20);
    assert_eq!(
        g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
            .count(),
        hand_before
    );
}
