//! `Filter::Stat`: an object's mana value, power or toughness compared with a number, X, its
//! source's power or an evaluated amount. Each test shows one reading the rules fix: X on the
//! stack and on the battlefield, a face-down object's mana value, a negative power, a lower
//! bound on toughness, the last known power of a source that left, and the one-value limit the
//! definition check holds.

use vellum_card::effect::build::{destroy, permanents, target};
use vellum_card::prelude::{
    mana_value_at_least, mana_value_is_x, power_at_most, toughness_at_least,
};
use vellum_card::{
    Ability, Amount, CardDef, Castings, Comparison, Cost, CounterKind, Effect, Face, FaceIx,
    Filter, Malformed, ManaCost, Players, RuleChange, Span, Stat, StatValue, Tally, TargetKind,
    TargetSpec, Types, Words, card,
};
use vellum_kernel::filter::Evaluate;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::{StackEntry, StackItem, Zone};
use crate::facade::zones::counters;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

/// A 2/2 costing {2}.
static BEAR: CardDef = card(
    "Test Stat Bear",
    &[Face {
        cost: ManaCost::generic(2),
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
/// A 2/4 costing {3}.
static WALL: CardDef = card(
    "Test Stat Wall",
    &[Face {
        cost: ManaCost::generic(3),
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(4),
        ..Face::EMPTY
    }],
);
/// A 3/3 with mentor: "Whenever this creature attacks, put a +1/+1 counter on target attacking
/// creature with lesser power."
static MENTOR: CardDef = card(
    "Test Stat Mentor",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::mentor()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// An artifact costing {X}.
static X_ARTIFACT: CardDef = card(
    "Test Stat X Artifact",
    &[Face {
        cost: ManaCost::X,
        has_mana_cost: true,
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
);
/// An instant costing {X}{2}, as Hydroid Krasis's {X}{G}{U} counts.
static X_SPELL: CardDef = card(
    "Test Stat X Spell",
    &[Face {
        cost: ManaCost {
            x: 1,
            ..ManaCost::generic(2)
        },
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()],
        ..Face::EMPTY
    }],
);

/// {X}{1}: Destroy target nonland permanent with mana value X.
static REMOVE: CardDef = card(
    "Test Stat Removal",
    &[Face::EMPTY
        .cost(vellum_card::mana("{X}{1}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), mana_value_is_x()]),
            ))
            .effect(&destroy(target()))])],
);

static FREE: CardDef = card(
    "Test Free Spells",
    &[Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            Filter::Any,
            Some(Zone::Hand),
        ))])],
);

/// Destroy target creature with power X.
static POWER: CardDef = card(
    "Test Power Removal",
    &[Face::EMPTY
        .cost(ManaCost::X)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::Equal, StatValue::X),
                ]),
            ))
            .effect(&destroy(target()))])],
);

/// Target a creature and an artifact with the same mana value X.
static PAIR: CardDef = card(
    "Test Matching Pair",
    &[Face::EMPTY
        .cost(ManaCost::X)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is_x()]),
            ),
        ])])],
);

/// Players cannot cast spells with mana value greater than two.
static LIMIT: CardDef = card(
    "Test Stat Cast Limit",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: vellum_card::Governed::CastSpells(Filter::stat(
                Stat::ManaValue,
                Comparison::MoreThan,
                StatValue::Amount(&Amount::Fixed(2)),
            )),
            when: vellum_card::When::Never,
        })])],
);

/// Its first ability names the creatures that attacked you and its second counts the lands you
/// tapped for mana, which has the game keep both.
static WATCHER: CardDef = card(
    "Test Stat Watcher",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&destroy(permanents(Filter::AttackedYouThisTurn))),
        Ability::activated(Cost::NONE).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Tally(Players::You, Tally::LandsTappedForMana, Span::ThisTurn),
        }),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &WALL,
    &MENTOR,
    &X_ARTIFACT,
    &X_SPELL,
    &REMOVE,
    &FREE,
    &POWER,
    &PAIR,
    &LIMIT,
    &WATCHER,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (2, BEAR.name),
    (2, WALL.name),
    (1, MENTOR.name),
    (1, X_ARTIFACT.name),
    (1, X_SPELL.name),
    (1, REMOVE.name),
    (1, FREE.name),
    (1, POWER.name),
    (1, PAIR.name),
    (1, LIMIT.name),
    (1, WATCHER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn mine(g: &mut Game, name: &str) -> Slot {
    g.give(g.me, name, Zone::Battlefield)
}

/// Whether `filter` passes the object in `slot` for the starting player, with `x` as the
/// number its reader passes.
fn passes(g: &Game, filter: Filter, slot: Slot, x: u32) -> bool {
    filter.matches_x(&g.s, &g.t, slot, g.me, &Words::NONE, x)
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::default()).unwrap();
}

#[test]
fn mana_value_x_reads_the_announced_x_and_an_x_cost_on_the_battlefield_is_zero() {
    let mut g = game();
    let bear = mine(&mut g, BEAR.name);
    // Repeal's "nonland permanent with mana value X": the X the spell announced.
    assert!(passes(&g, mana_value_is_x(), bear, 2));
    assert!(!passes(&g, mana_value_is_x(), bear, 1));
    assert!(!passes(&g, mana_value_is_x(), bear, 3));
    // See CR 202.3e: "X is treated as 0 while the object is not on the stack".
    let artifact = mine(&mut g, X_ARTIFACT.name);
    assert!(passes(&g, mana_value_is_x(), artifact, 0));
    assert!(!passes(&g, mana_value_is_x(), artifact, 1));
}

fn removal(g: &mut Game, lands: usize) -> Slot {
    for _ in 0..lands {
        mine(g, LAND.name);
    }
    g.give(g.me, REMOVE.name, Zone::Hand)
}

#[test]
fn the_only_target_needs_an_affordable_nonzero_x() {
    let mut g = game();
    let spell = removal(&mut g, 2);
    let bear = mine(&mut g, BEAR.name);
    assert!(!g.offers_cast(spell));
    mine(&mut g, LAND.name);
    assert!(g.offers_cast(spell));
    // The only legal X and target are chosen automatically.
    g.pick(cast(spell));
    assert_eq!(g.s.stack()[0].x, 2);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
}

#[test]
fn mana_alone_does_not_make_a_required_target_available() {
    let mut g = game();
    let spell = removal(&mut g, 3);
    assert!(!g.offers_cast(spell));
}

#[test]
fn the_x_prompt_skips_gaps_and_resolution_rechecks_the_announced_value() {
    let mut g = game();
    let spell = removal(&mut g, 3);
    let artifact = mine(&mut g, X_ARTIFACT.name);
    let bear = mine(&mut g, BEAR.name);
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 2);
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Number(0)));
    assert_eq!(d.candidates.option(Choice(1)), Some(Opt::Number(2)));
    g.pick(Opt::Number(2));
    assert_eq!(
        g.s.stack()[0].targets.as_slice()[0].as_object(),
        Some(g.s.object_ref(bear))
    );
    // Turning the creature face down changes its mana value to zero without
    // changing its identity. The spell loses its only legal target (CR 608.2b).
    g.s.board().set_face(bear, FaceIx::DOWN);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(artifact).zone(), Zone::Battlefield);
}

#[test]
fn a_free_cast_requires_a_target_at_zero_even_with_mana_available() {
    let mut g = game();
    let spell = removal(&mut g, 3);
    mine(&mut g, FREE.name);
    mine(&mut g, BEAR.name);
    let free = Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    };
    let d = g.current();
    assert!(index_of(&d, cast(spell)).is_some());
    assert!(index_of(&d, free).is_none());
    let artifact = mine(&mut g, X_ARTIFACT.name);
    g.pick(free);
    assert_eq!(g.s.stack()[0].x, 0);
    g.pass_both();
    assert_eq!(g.s.object(artifact).zone(), Zone::Graveyard);
}

#[test]
fn a_mana_value_limit_rules_out_an_otherwise_affordable_x() {
    let mut g = game();
    let spell = removal(&mut g, 3);
    mine(&mut g, LIMIT.name);
    mine(&mut g, BEAR.name);
    assert!(!g.offers_cast(spell));
    mine(&mut g, X_ARTIFACT.name);
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.stack()[0].x, 0);
}

#[test]
fn all_required_targets_must_work_for_the_same_x() {
    let mut g = game();
    let spell = g.give(g.me, PAIR.name, Zone::Hand);
    mine(&mut g, LAND.name);
    mine(&mut g, LAND.name);
    mine(&mut g, BEAR.name);
    mine(&mut g, X_ARTIFACT.name);
    assert!(!g.offers_cast(spell));
    mine(&mut g, MENTOR.name);
    assert!(g.offers_cast(spell));
}

#[test]
fn large_preserves_an_isolated_power_above_u32() {
    use crate::facade::ids::LargeSlot;
    use crate::facade::{Large, Replay, Scratch, Step, apply, next};
    use vellum_kernel::SlotId as _;

    let mut g = game();
    g.give(g.me, LAND.name, Zone::Hand);
    let small = g.give(g.me, POWER.name, Zone::Hand);
    let spell: LargeSlot = small.to().unwrap();
    let bear: LargeSlot = mine(&mut g, BEAR.name).to().unwrap();
    mine(&mut g, WALL.name);
    let mut large = g.s.widen();
    let power = u64::from(u32::MAX) + 18;
    let creature = large.current(large.object_ref(bear)).unwrap();
    large
        .add_counters(creature, CounterKind::PlusOne, power - 2, false)
        .unwrap();
    large
        .add_mana(g.me, None, vellum_card::ManaColor::White, power + 100)
        .unwrap();
    let mut scratch = Scratch::<Large>::new();
    let Step::Decide(d) = next(&mut large, &g.t, &mut scratch, &mut Replay) else {
        panic!("expected priority");
    };
    let choice = (0..d.len())
        .map(|i| Choice(u16::try_from(i).unwrap()))
        .find(|&choice| {
            matches!(d.candidates.option(choice), Some(Opt::Cast { slot, .. }) if slot == spell)
        })
        .expect("can cast the removal spell");
    apply(&mut large, &g.t, &mut scratch, &mut Replay, choice);
    let Step::Decide(d) = next(&mut large, &g.t, &mut scratch, &mut Replay) else {
        panic!("expected the two creature powers");
    };
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 2);
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Number(2)));
    assert_eq!(d.candidates.option(Choice(1)), Some(Opt::Number(power)));
    apply(&mut large, &g.t, &mut scratch, &mut Replay, Choice(1));
    // With only one legal target, the next choice is whether to play the land.
    let Step::Decide(after) = next(&mut large, &g.t, &mut scratch, &mut Replay) else {
        panic!("expected priority after resolution");
    };
    assert_eq!(after.kind, DecisionKind::Priority);
    assert!(large.stack().is_empty());
    assert_eq!(large.object(bear).zone(), Zone::Graveyard);
}

#[test]
fn a_spell_on_the_stack_counts_its_x_in_its_mana_value() {
    let mut g = game();
    let slot = g.give(g.me, X_SPELL.name, Zone::Hand);
    // In hand, {X}{2} has mana value 2.
    assert!(!passes(&g, mana_value_at_least(4), slot, 0));
    g.s.board().place(slot, Zone::Stack).unwrap();
    let entry = StackEntry {
        x: 3,
        ..StackEntry::new(StackItem::Spell {
            object: g.s.object_ref(slot),
            card: g.s.copiable(slot).record(&g.t).0,
            face: FaceIx::FRONT,
            controller: g.me,
            costs: Castings::NONE,
            paid: None,
        })
    };
    g.s.put_on_stack(&mut g.x.events, entry).unwrap();
    // Disdainful Stroke's "spell with mana value 4 or greater": X=3 makes it 5.
    assert_eq!(g.s.mana_value(&g.t, slot), 5);
    assert!(passes(&g, mana_value_at_least(4), slot, 0));
    assert!(!passes(&g, mana_value_at_least(6), slot, 0));
}

#[test]
fn a_face_down_permanent_has_mana_value_zero() {
    let mut g = game();
    let wall = mine(&mut g, WALL.name);
    assert!(passes(&g, mana_value_at_least(3), wall, 0));
    // See CR 708.2a: a face-down permanent has no mana cost.
    g.s.board().set_face(wall, FaceIx::DOWN);
    assert!(!passes(&g, mana_value_at_least(1), wall, 0));
    assert!(passes(
        &g,
        Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Number(0)),
        wall,
        0
    ));
}

#[test]
fn a_negative_power_compares_as_a_negative_number() {
    let mut g = game();
    let wall = mine(&mut g, WALL.name);
    let permanent = g.s.permanent(g.s.object_ref(wall)).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    counters::add(
        &mut game,
        permanent,
        CounterKind::MinusOne,
        3,
        crate::facade::zones::counters::Putter::effect(crate::facade::ids::Seat::P0),
    )
    .unwrap();
    refresh(&mut g);
    // A 2/4 with three -1/-1 counters is -1/1. See CR 107.1b: "If a calculation or comparison
    // needs to use a negative value, it does so."
    assert!(passes(&g, power_at_most(1), wall, 0));
    assert!(passes(&g, power_at_most(-1), wall, 0));
    assert!(!passes(&g, power_at_most(-2), wall, 0));
}

#[test]
fn toughness_n_or_greater_is_a_lower_bound() {
    let mut g = game();
    let bear = mine(&mut g, BEAR.name);
    let wall = mine(&mut g, WALL.name);
    refresh(&mut g);
    assert!(passes(&g, toughness_at_least(3), wall, 0));
    assert!(passes(&g, toughness_at_least(4), wall, 0));
    assert!(!passes(&g, toughness_at_least(5), wall, 0));
    assert!(!passes(&g, toughness_at_least(3), bear, 0));
}

/// Plays the starting player's combat from its beginning with `attackers` attacking, and
/// stops with priority in the declare attackers step once every attack trigger is on the stack.
fn declare(g: &mut Game, attackers: &[Slot]) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut attacking = attackers.iter();
    loop {
        let d = g.current();
        match d.kind {
            DecisionKind::Attacker => match attacking.next() {
                Some(&slot) => g.pick(Opt::Attack { slot, band: None }),
                None => g.pick(Opt::Done),
            },
            DecisionKind::AttackTarget => g.pick(Opt::Defender(None)),
            DecisionKind::Priority if g.s.turn().step() == TurnStep::DeclareAttackers => return,
            _ => g.choose(Choice(0)),
        }
    }
}

#[test]
fn source_power_uses_the_last_known_power_of_a_source_that_left() {
    let mut g = game();
    let mentor = mine(&mut g, MENTOR.name);
    let bear = mine(&mut g, BEAR.name);
    declare(&mut g, &[mentor, bear]);
    assert_eq!(g.s.stack().len(), 1, "mentor's trigger targets the 2/2");
    // The mentor is destroyed before its trigger resolves. See CR 608.2h: "the effect uses the
    // object's last known information", a power of 3.
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        mentor,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(u32::from(g.s.counters_of(bear, CounterKind::PlusOne)), 1);
}

static TWO_VALUES: &[TargetSpec] = &[TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        mana_value_is_x(),
        Filter::stat(
            Stat::Power,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Fixed(1)),
        ),
    ]),
)];

/// "Destroy target permanent with mana value X and power at most 1", written with two values
/// its reader would have to pass.
static TWO_VALUE_SPELL: CardDef = CardDef {
    name: "Test Two Values",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::X,
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().targeting(TWO_VALUES)],
        ..Face::EMPTY
    }],
    tokens: &[],
};

#[test]
fn a_filter_with_two_values_other_than_numbers_fails_the_check() {
    assert_eq!(TWO_VALUE_SPELL.check(), Err(Malformed::TwoStatValues));
}

static AMOUNT_TARGET: &[TargetSpec] = &[TargetSpec::one(
    TargetKind::Permanent,
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Fixed(1)),
    ),
)];

static AMOUNT_TARGET_SPELL: CardDef = CardDef {
    name: "Test Amount Target",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell().targeting(AMOUNT_TARGET)],
        ..Face::EMPTY
    }],
    tokens: &[],
};

#[test]
fn a_target_filter_with_an_amount_fails_the_check() {
    assert_eq!(
        AMOUNT_TARGET_SPELL.check(),
        Err(Malformed::StatValue(StatValue::Amount(&Amount::Fixed(1))))
    );
}

/// "With mana value less than or equal to the number of rust counters on it."
const RUSTED: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::OwnCounters(CounterKind::Rust),
);

#[test]
fn a_mana_value_compares_with_the_counters_on_the_object_itself() {
    let mut g = game();
    let free = mine(&mut g, X_ARTIFACT.name);
    let bear = mine(&mut g, BEAR.name);
    let wall = mine(&mut g, WALL.name);
    assert!(passes(&g, RUSTED, free, 0), "0 is at most no counters");
    for (slot, kind) in [(bear, CounterKind::Rust), (wall, CounterKind::PlusOne)] {
        assert!(!passes(&g, RUSTED, slot, 0));
        let by = counters::Putter::effect(g.me);
        let object = g.s.permanent_at(slot).unwrap();
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        counters::add(&mut game, object, kind, 3, by).unwrap();
    }
    assert!(passes(&g, RUSTED, bear, 0));
    assert!(!passes(&g, RUSTED, wall, 0), "counters of another kind");
}

#[test]
fn a_controller_who_controls_a_permanent_is_the_candidates_own() {
    let mut g = game();
    let my_bear = mine(&mut g, BEAR.name);
    let their_bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    refresh(&mut g);
    let controls = |types| Filter::ControllerControls(Box::leak(Box::new(Filter::Types(types))));
    assert!(!passes(&g, controls(Types::LAND), their_bear, 0));
    g.give(g.them, LAND.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(passes(&g, controls(Types::LAND), their_bear, 0));
    assert!(!passes(&g, controls(Types::LAND), my_bear, 0));
    assert!(passes(&g, controls(Types::CREATURE), my_bear, 0), "itself");
}

#[test]
fn an_attack_is_remembered_for_the_player_attacked_alone() {
    let mut g = game();
    let attacker = mine(&mut g, BEAR.name);
    let idle = mine(&mut g, BEAR.name);
    declare(&mut g, &[attacker]);
    let remembers = |g: &Game, slot, you| {
        Filter::AttackedYouThisTurn.matches(&g.s, &g.t, slot, you, &Words::NONE)
    };
    assert!(remembers(&g, attacker, g.them));
    assert!(!remembers(&g, attacker, g.me), "its own controller");
    assert!(!remembers(&g, idle, g.them));
    // It is a new object once it has left (see CR 400.7).
    for zone in [Zone::Hand, Zone::Battlefield] {
        let events = &mut g.x.events;
        event::move_one(&mut g.s, &g.t, events, attacker, zone, Reason::Effect).unwrap();
    }
    assert!(!remembers(&g, attacker, g.them));
}
