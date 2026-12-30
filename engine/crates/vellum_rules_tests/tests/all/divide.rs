//! Divided damage and distributed counters with a fixed or X total (CR 601.2c, CR 601.2d).

use vellum_card::effect::build::{
    choosing_some, deal_x_divided, distribute_among, distribute_counters, draw, exile,
    graveyard_of, lose_life, permanents, sequence, target, you,
};
use vellum_card::filter::stat::power_at_least;
use vellum_card::{
    Ability, Amount, CardDef, Colors, CounterKind, DividedTotal, Duration, Effect, Face, Filter,
    ManaCost, Modal, Mode, ModeCount, Modification, Objects, Protection, Purpose, SpecIx,
    TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::layout::Large;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Scratch, StallReason,
    apply,
};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(3),
    toughness: Some(5),
    has_mana_cost: true,
    ..Face::EMPTY
};

static BEAR_A: CardDef = card("Test Divide Creature A", &CREATURE);
static BEAR_B: CardDef = card("Test Divide Creature B", &CREATURE);

const ABZAN_CHARM_FACE: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    abilities: &[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::exactly(1),
        repeat: false,
        extra: None,
        shared: None,
        modes: &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_least(3),
                ]))],
            ),
            Mode::new(&sequence(&[draw(you(), 2), lose_life(you(), 2)]), &[]),
            Mode::new(
                &distribute_counters(CounterKind::PlusOne, 2),
                &[TargetSpec::creature().range(1, 2)],
            ),
        ],
        spree: false,
        escalate: ManaCost::NONE,
    })],
    ..Face::EMPTY
};
static CHARM: CardDef = card("Test Abzan Charm", &ABZAN_CHARM_FACE);

const FOUR_COUNTERS_FACE: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::creature().range(1, 4))
        .effect(&distribute_counters(CounterKind::PlusOne, 4))],
    ..Face::EMPTY
};
static FOUR_COUNTERS: CardDef = card("Test Four Counters", &FOUR_COUNTERS_FACE);

/// "Distribute X +1/+1 counters among any number of target creatures, where X is the number of
/// creature cards in your graveyard as you cast this spell."
const COUNTED_FACE: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::Count(&Objects::Matching(
                    &graveyard_of(&you()),
                    Filter::Types(Types::CREATURE),
                ))),
            },
        })],
    ..Face::EMPTY
};
static COUNTED: CardDef = card("Test Counted Counters", &COUNTED_FACE);

const AMONG_UNTARGETED_FACE: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    abilities: &[Ability::spell().effect(&distribute_among(
        permanents(Filter::Types(Types::CREATURE)),
        CounterKind::PlusOne,
        3,
    ))],
    ..Face::EMPTY
};
static AMONG_UNTARGETED: CardDef = card("Test Counters Among Untargeted", &AMONG_UNTARGETED_FACE);

const AMONG_SOME_FACE: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    abilities: &[Ability::spell().effect(
        &const {
            choosing_some(distribute_among(
                permanents(Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
                3,
            ))
        },
    )],
    ..Face::EMPTY
};
static AMONG_SOME: CardDef = card("Test Counters Among Some", &AMONG_SOME_FACE);

const ROLLING_THUNDER_FACE: Face = Face {
    types: Types::SORCERY,
    colors: Colors::RED,
    cost: ManaCost {
        x: 1,
        ..ManaCost::NONE
    },
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::PermanentOrPlayer,
            Filter::Any,
        ))
        .effect(&deal_x_divided())],
    ..Face::EMPTY
};
static THUNDER: CardDef = card("Test Rolling Thunder", &ROLLING_THUNDER_FACE);

const EXILE_FACE: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))],
    ..Face::EMPTY
};
static EXILE_SPELL: CardDef = card("Test Exile Target", &EXILE_FACE);

const PROTECTION_FACE: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Modify {
            objects: target(),
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
            duration: Duration::EndOfTurn,
        })],
    ..Face::EMPTY
};
static GIVE_PROT_RED: CardDef = card("Test Protection From Red", &PROTECTION_FACE);

const FORK_FACE: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    abilities: &[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::CopySpell {
            spells: Objects::Target(SpecIx::new(0)),
            count: Amount::Fixed(1),
            except: None,
            new_targets: false,
            controller: vellum_card::Players::You,
        })],
    ..Face::EMPTY
};
static FORK: CardDef = card("Test Fork", &FORK_FACE);

const MOUNTAIN_FACE: Face = Face {
    types: Types::LAND,
    abilities: &[Ability::mana(
        vellum_card::Cost::TAP,
        vellum_card::ManaSet::one(vellum_card::ManaColor::Red),
    )],
    ..Face::EMPTY
};
static RED_LAND: CardDef = card("Test Red Land", &MOUNTAIN_FACE);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &RED_LAND,
    &BEAR_A,
    &BEAR_B,
    &CHARM,
    &FOUR_COUNTERS,
    &AMONG_UNTARGETED,
    &THUNDER,
    &EXILE_SPELL,
    &GIVE_PROT_RED,
    &FORK,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (12, RED_LAND.name),
    (12, BEAR_A.name),
    (4, BEAR_B.name),
    (4, CHARM.name),
    (4, FOUR_COUNTERS.name),
    (4, AMONG_UNTARGETED.name),
    (4, THUNDER.name),
    (4, EXILE_SPELL.name),
    (4, GIVE_PROT_RED.name),
    (4, FORK.name),
];

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
        faces: core::slice::from_ref(face),
    }
}

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

#[test]
fn charm_mode_3_puts_two_counters_on_one_target() {
    let mut g = game();
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let b = g.give(g.me, BEAR_B.name, Zone::Battlefield);
    let charm = g.give(g.me, CHARM.name, Zone::Hand);

    g.pick(cast(charm));
    g.pick(Opt::Number(2));
    g.pick(Opt::Number(1));
    g.pick_object(a);
    g.pass_both();

    assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 2);
    assert_eq!(g.s.counters_of(b, CounterKind::PlusOne), 0);
}

#[test]
fn charm_mode_3_puts_one_counter_on_each_of_two_targets() {
    let mut g = game();
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let b = g.give(g.me, BEAR_B.name, Zone::Battlefield);
    let charm = g.give(g.me, CHARM.name, Zone::Hand);

    g.pick(cast(charm));
    g.pick(Opt::Number(2));
    g.pick(Opt::Number(2));
    g.pick_object(a);
    // `b` is the only remaining target, so the engine picks it automatically.
    g.pass_both();

    assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 1);
    assert_eq!(g.s.counters_of(b, CounterKind::PlusOne), 1);
}

#[test]
fn charm_mode_3_illegal_target_loses_its_counter_and_other_keeps_one() {
    let mut g = game();
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let b = g.give(g.me, BEAR_B.name, Zone::Battlefield);
    let charm = g.give(g.me, CHARM.name, Zone::Hand);
    let exile_spell = g.give(g.them, EXILE_SPELL.name, Zone::Hand);

    g.pick(cast(charm));
    g.pick(Opt::Number(2));
    g.pick(Opt::Number(2));
    g.pick_object(a);

    // Opponent gets priority and exiles `a` in response.
    g.pick(cast(exile_spell));
    g.pick_object(a);
    g.pass_both();
    assert_eq!(g.s.object(a).zone(), Zone::Exile);

    // Charm resolves: `b` gets only its 1 counter; the counter meant for `a` is lost.
    g.pass_both();
    assert_eq!(g.s.counters_of(b, CounterKind::PlusOne), 1);
}

#[test]
fn charm_modes_1_and_2_are_unaffected() {
    let mut g = game();
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let charm1 = g.give(g.me, CHARM.name, Zone::Hand);
    let charm2 = g.give(g.me, CHARM.name, Zone::Hand);
    let life_before = g.s.player(g.me).life();
    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();

    // Mode 1: exile target creature with power >= 3 (`a` is the only creature, auto-targeted).
    g.pick(cast(charm1));
    g.pick(Opt::Number(0));
    g.pass_both();
    assert_eq!(g.s.object(a).zone(), Zone::Exile);

    // Mode 2: draw 2 cards and lose 2 life (only legal mode with no creatures on board, auto-chosen).
    g.pick(cast(charm2));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life_before - 2);
    // Cast two charms (-2) and drew two (+2) => same hand size as before.
    assert_eq!(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(), hand_before);
}

#[test]
fn distribute_four_counters_asks_distribute_counters_and_applies_split() {
    let mut g = game();
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let b = g.give(g.me, BEAR_B.name, Zone::Battlefield);
    let spell = g.give(g.me, FOUR_COUNTERS.name, Zone::Hand);

    g.pick(cast(spell));
    g.pick(Opt::Number(2));
    g.pick_object(a);

    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::DistributeCounters);
    g.pick(Opt::Number(3));
    g.pass_both();

    assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 3);
    assert_eq!(g.s.counters_of(b, CounterKind::PlusOne), 1);
}

fn counted_game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR_A, &BEAR_B, &COUNTED]);
    let deck: &Decklist = &[
        (40, LAND.name),
        (8, BEAR_A.name),
        (4, BEAR_B.name),
        (4, COUNTED.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// A spell counts the total it divides as it is cast: the creature cards in its caster's graveyard
/// alone, however many there are as it resolves (see CR 601.2d).
#[test]
fn a_spell_divides_an_amount_counted_as_it_is_cast() {
    for grows in [false, true] {
        let mut g = counted_game();
        let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
        let b = g.give(g.me, BEAR_B.name, Zone::Battlefield);
        let buried = [(); 3].map(|()| g.give(g.me, BEAR_A.name, Zone::Graveyard));
        g.give(g.me, LAND.name, Zone::Graveyard);
        g.give(g.them, BEAR_A.name, Zone::Graveyard);
        let spell = g.give(g.me, COUNTED.name, Zone::Hand);

        g.pick(cast(spell));
        g.pick(Opt::Number(2));
        g.pick_object(a);
        let d = g.decide();
        assert_eq!(d.prompt.purpose, Purpose::DistributeCounters);
        assert_eq!(d.len(), 2, "three counters, at least one for each target");
        g.pick(Opt::Number(2));

        if grows {
            g.give(g.me, BEAR_A.name, Zone::Graveyard);
        } else {
            g.s.board().place(buried[0], Zone::Exile).unwrap();
            g.s.board().place(buried[1], Zone::Exile).unwrap();
        }
        g.pass_both();
        assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 2);
        assert_eq!(g.s.counters_of(b, CounterKind::PlusOne), 1);
    }
}

/// With no creature card in the graveyard there is nothing to divide, so it can have no target.
#[test]
fn a_spell_that_counts_nothing_to_divide_has_no_target() {
    let mut g = counted_game();
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let spell = g.give(g.me, COUNTED.name, Zone::Hand);
    g.pick(cast(spell));
    assert!(g.s.stack()[0].targets.is_empty());
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 0);
}

/// Counters distributed on resolution: a creature given none is not chosen, no creature is
/// asked about once no counter is left, and the last one gets what is left without a question.
#[test]
fn counters_among_untargeted_creatures_can_skip_one_and_run_out() {
    let mut g = game();
    let mut creatures =
        [BEAR_A.name, BEAR_B.name, BEAR_A.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    // The creatures are asked about in the order of their slots.
    creatures.sort();
    let shares = |g: &Game| creatures.map(|slot| g.s.counters_of(slot, CounterKind::PlusOne));

    let spell = g.give(g.me, AMONG_UNTARGETED.name, Zone::Hand);
    g.pick(cast(spell));
    assert!(g.s.stack()[0].targets.is_empty());
    g.pass_both();
    assert_eq!(g.decide().prompt.purpose, Purpose::May);
    g.pick(Opt::Yes);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::DistributeCounters);
    let offered: Vec<_> = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .collect();
    assert_eq!(offered, [0, 1, 2, 3].map(Opt::Number));
    g.pick(Opt::Number(0));
    g.pick(Opt::Number(1));
    assert_eq!(shares(&g), [0, 1, 2]);

    let spell = g.give(g.me, AMONG_UNTARGETED.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick(Opt::Yes);
    g.pick(Opt::Number(3));
    assert_eq!(shares(&g), [3, 1, 2]);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
}

/// "Among one, two, or three creatures" asks for the shares at once: none cannot be chosen.
#[test]
fn a_distribution_among_some_creatures_cannot_choose_none() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR_A, &AMONG_SOME]);
    let deck: &Decklist = &[(40, LAND.name), (8, BEAR_A.name), (12, AMONG_SOME.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let a = g.give(g.me, BEAR_A.name, Zone::Battlefield);
    let spell = g.give(g.me, AMONG_SOME.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.counters_of(a, CounterKind::PlusOne), 3);
}

#[test]
fn rolling_thunder_x_3_splits_between_creature_and_player() {
    let mut g = game();
    for _ in 0..3 {
        g.give(g.me, RED_LAND.name, Zone::Battlefield);
    }
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    let life_before = g.s.player(g.them).life();

    g.pick(cast(thunder));
    g.pick(Opt::Number(3));
    // Each target receives at least 1 of the 3 damage, so there are at most 3; none is legal.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    let counts: Vec<_> = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .collect();
    assert_eq!(counts, [0, 1, 2, 3].map(Opt::Number));
    g.pick(Opt::Number(2));
    g.pick(Opt::Object(a));
    g.pick(Opt::Player(g.them));

    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::DivideDamage);
    g.pick(Opt::Number(2));
    g.pass_both();

    assert_eq!(g.s.object(a).damage(), 2);
    assert_eq!(g.s.player(g.them).life(), life_before - 1);
}

/// "Any number of targets" allows none (CR 115.6), even where the only other choice is to target
/// one creature.
#[test]
fn a_positive_x_may_be_divided_among_no_targets() {
    let mut g = game();
    g.give(g.me, RED_LAND.name, Zone::Battlefield);
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    let life = [g.me, g.them].map(|seat| g.s.player(seat).life());

    g.pick(cast(thunder));
    g.pick(Opt::Number(1));
    assert_eq!(g.decide().kind, DecisionKind::TargetCount);
    g.pick(Opt::Number(0));
    assert!(g.s.stack()[0].targets.is_empty());
    g.pass_both();

    assert_eq!(g.s.object(a).damage(), 0);
    assert_eq!([g.me, g.them].map(|seat| g.s.player(seat).life()), life);
    assert_eq!(g.s.object(thunder).zone(), Zone::Graveyard);
}

#[test]
fn rolling_thunder_x_0_has_no_targets_and_does_nothing() {
    let mut g = game();
    g.give(g.me, RED_LAND.name, Zone::Battlefield);
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    let life_before = g.s.player(g.them).life();

    g.pick(cast(thunder));
    g.pick(Opt::Number(0));
    // With X = 0, only 0 targets is legal, so TargetCount is auto-chosen and the spell is on the stack.
    assert!(g.s.stack()[0].targets.is_empty());
    g.pass_both();

    assert_eq!(g.s.object(a).damage(), 0);
    assert_eq!(g.s.player(g.them).life(), life_before);
    assert_eq!(g.s.object(thunder).zone(), Zone::Graveyard);
}

#[test]
fn a_divided_x_above_255_is_offered_after_widening() {
    let mut g = game();
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    for color in [vellum_card::ManaColor::Red, vellum_card::ManaColor::Green] {
        g.s.add_mana(g.me, None, color, 128).unwrap();
    }
    let choice = super::cast::index_of(&g.decide(), cast(thunder)).unwrap();
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
    assert!(crate::facade::engine::decision(&g.s, &g.t, &mut g.x.events).is_err());
    let wide = g.s.widen();
    let mut scratch = Scratch::<Large>::new();
    let d = crate::facade::engine::decision(&wide, &g.t, &mut scratch.events).unwrap();
    assert_eq!(d.kind, DecisionKind::X);
    assert!(d.candidates.options().any(|opt| opt == Opt::Number(256)));
}

#[test]
fn rolling_thunder_x_10_among_10_targets_continues_in_large() {
    let mut g = game();
    for _ in 0..10 {
        g.give(g.me, RED_LAND.name, Zone::Battlefield);
    }
    for _ in 0..10 {
        g.give(g.them, BEAR_A.name, Zone::Battlefield);
    }
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);

    g.pick(cast(thunder));
    g.pick(Opt::Number(10));
    g.pick(Opt::Number(10));

    let them = g.them;
    let pick_opponent_creature = |s: &crate::facade::State, d: &crate::facade::Decision| {
        (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| {
                matches!(
                    d.candidates.option(c),
                    Some(Opt::Object(slot)) if s.controller(slot) == them
                )
            })
            .expect("an opponent creature target")
    };

    // Choosing targets 1..=8 fits in Small; the 9th target stalls with Capacity and continues in Large.
    for _ in 0..8 {
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::Target);
        let c = pick_opponent_creature(&g.s, &d);
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, c);
    }
    let before = g.s;
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Target);
    let ninth = pick_opponent_creature(&g.s, &d);
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, ninth);
    assert_eq!(g.s.outcome(), Some(Outcome::Stalled(StallReason::Capacity)));

    let mut wide = before.widen();
    let mut scratch = Scratch::<Large>::new();
    apply(&mut wide, &g.t, &mut scratch, &mut Replay, ninth);
    assert_eq!(wide.stack()[0].targets.len(), 9);

    // Choose the 10th target in Large.
    let d = crate::facade::engine::decision(&wide, &g.t, &mut scratch.events).unwrap();
    assert_eq!(d.kind, DecisionKind::Target);
    let tenth = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Object(slot)) if wide.controller(slot) == g.them
            )
        })
        .expect("10th target in Large");
    apply(&mut wide, &g.t, &mut scratch, &mut Replay, tenth);
    assert_eq!(wide.stack()[0].targets.len(), 10);

    // Both players pass so Rolling Thunder resolves in Large.
    for _ in 0..2 {
        crate::facade::continuous::layers::refresh(&mut wide, &g.t, &mut scratch.events).unwrap();
        let d = crate::facade::engine::decision(&wide, &g.t, &mut scratch.events).unwrap();
        assert_eq!(d.kind, DecisionKind::Priority);
        apply(&mut wide, &g.t, &mut scratch, &mut Replay, Choice(0));
    }

    let damaged = wide
        .battlefield()
        .iter()
        .filter(|&&slot| wide.controller(slot) == g.them && wide.object(slot).damage() == 1)
        .count();
    assert_eq!(damaged, 10);
}

#[test]
fn rolling_thunder_copy_keeps_announced_division() {
    let mut g = game();
    for _ in 0..3 {
        g.give(g.me, RED_LAND.name, Zone::Battlefield);
    }
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    let fork = g.give(g.me, FORK.name, Zone::Hand);
    let life_before = g.s.player(g.them).life();

    g.pick(cast(thunder));
    g.pick(Opt::Number(3));
    g.pick(Opt::Number(2));
    g.pick(Opt::Object(a));
    g.pick(Opt::Player(g.them));
    g.pick(Opt::Number(2));

    // Copy Rolling Thunder while it is on the stack.
    g.pick(cast(fork));
    // Fork resolves and puts the copy on the stack; both copy and original resolve.
    g.pass_both();
    g.pass_both();
    g.pass_both();

    // Both original and copy dealt 2 to `a` (total 4) and 1 to opponent (total 2).
    assert_eq!(g.s.object(a).damage(), 4);
    assert_eq!(g.s.player(g.them).life(), life_before - 2);
}

#[test]
fn rolling_thunder_target_with_protection_gets_nothing() {
    let mut g = game();
    for _ in 0..3 {
        g.give(g.me, RED_LAND.name, Zone::Battlefield);
    }
    let a = g.give(g.them, BEAR_A.name, Zone::Battlefield);
    let thunder = g.give(g.me, THUNDER.name, Zone::Hand);
    let prot = g.give(g.them, GIVE_PROT_RED.name, Zone::Hand);
    let life_before = g.s.player(g.them).life();

    g.pick(cast(thunder));
    g.pick(Opt::Number(3));
    g.pick(Opt::Number(2));
    g.pick(Opt::Object(a));
    g.pick(Opt::Player(g.them));
    g.pick(Opt::Number(2));

    // Opponent gets priority and gives `a` protection from red in response (`a` is the only creature).
    g.pick(cast(prot));
    g.pass_both();

    // Rolling Thunder resolves: `a` is illegal (protection from red) and takes 0; opponent takes 1.
    g.pass_both();
    assert_eq!(g.s.object(a).damage(), 0);
    assert_eq!(g.s.player(g.them).life(), life_before - 1);
}
