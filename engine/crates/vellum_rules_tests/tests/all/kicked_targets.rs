//! "Choose any target, then choose another target for each time this spell was kicked"
//! (see CR 601.2b, see CR 601.2c), and a required target that "that player or that
//! planeswalker's controller" controls, which may be the first target again (see CR 115.3).

use vellum_card::definition::Shape;
use vellum_card::effect::build::{nth_target, target, this};
use vellum_card::phrases::targets_this;
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, CounterKind, DamageInstruction, Effect, Face,
    Keywords, LayerSpec, Modification, Objects, Players, Recipients, RuleChange, SpecIx, SpellCost,
    TargetKind, TargetSpec, Types, mana,
};

use super::cast::{Game, cast, index_of, object_index};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

static STORM: CardDef = CardDef {
    name: "Test Storm",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{X}{R}{R}"),
        types: Types::INSTANT,
        casting: &[CastingOption::Multikicker(mana("{1}"))],
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one_and_one_for_each_kick(
                TargetKind::PermanentOrPlayer,
                TargetSpec::any_target().filter,
            )])
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static TWIN: CardDef = CardDef {
    name: "Test Twin",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{R}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().targeting(&[TargetSpec::spell()]).effect(
            &vellum_card::effect::build::copy_spell_keeping_targets(target()),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "1 damage to target player or planeswalker and 1 damage to target creature that player or
/// that planeswalker's controller controls."
static BLAZE: CardDef = CardDef {
    name: "Test Blaze",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: mana("{R}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::PermanentOrPlayer,
                    Filter::Types(Types::PLANESWALKER),
                ),
                TargetSpec::creature().controlled_with_target(0),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::target(SpecIx::new(0)), Amount::Fixed(1)),
                    (Recipients::Permanents(nth_target(1)), Amount::Fixed(1)),
                ],
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static BEAR: CardDef = CardDef {
    name: "Test Big Bear",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(9),
        toughness: Some(9),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A second creature, so that two of them are two choices.
static CUB: CardDef = CardDef {
    name: "Test Big Cub",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(8),
        toughness: Some(8),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Spells your opponents cast that target this creature cost {2} more to cast."
static TAXER: CardDef = CardDef {
    name: "Test Taxer",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(7),
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A planeswalker that is a 5/5 creature too.
static AVATAR: CardDef = CardDef {
    name: "Test Avatar",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(4),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            ],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static MOUNTAIN: CardDef = CardDef {
    name: "Test Mountain",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(crate::facade::card::ManaSet::one(
            crate::facade::card::ManaColor::Red,
        ))],
        keywords: Keywords::NONE,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[
    &STORM, &TWIN, &BLAZE, &BEAR, &CUB, &TAXER, &WALKER, &AVATAR, &MOUNTAIN,
]);

const DECK: &Decklist = &[
    (20, "Test Mountain"),
    (4, "Test Storm"),
    (4, "Test Twin"),
    (4, "Test Blaze"),
    (4, "Test Big Bear"),
    (4, "Test Big Cub"),
    (4, "Test Taxer"),
    (4, "Test Walker"),
    (4, "Test Avatar"),
];

/// A game in which I have `mountains` Mountains.
fn game(mountains: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..mountains {
        g.give(g.me, MOUNTAIN.name, Zone::Battlefield);
    }
    g
}

/// The numbers offered for how often to kick.
fn kicks(g: &mut Game) -> Vec<u8> {
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Mode, "{d:?}");
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// The answer that chooses the permanent in `slot`, in either shape of the options.
fn offered(d: &Decision, slot: Slot) -> Option<Choice> {
    index_of(d, Opt::Object(slot)).or_else(|| object_index(d, slot))
}

fn choose_permanent(g: &mut Game, slot: Slot) {
    let d = g.decide();
    let choice = offered(&d, slot).unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
    g.choose(choice);
}

/// Casts the Test Storm with this X.
fn cast_storm(g: &mut Game, x: usize) {
    let storm = g.give(g.me, STORM.name, Zone::Hand);
    g.pick(cast(storm));
    // With nothing but {R}{R} to spend, X is 0 without being asked.
    if g.decide().kind == DecisionKind::X {
        g.choose(Choice::at(x));
    }
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

fn leaves(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
}

fn loyalty(g: &Game, slot: Slot) -> i64 {
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, CounterKind::Loyalty))
}

#[test]
fn kicks_stop_one_short_of_the_legal_targets_and_every_target_differs() {
    let mut g = game(10);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    cast_storm(&mut g, 4);
    // Two players and a creature: three targets, however much mana there is.
    assert_eq!(kicks(&mut g), [0, 1, 2]);
    g.pick(Opt::Number(2));
    // No number of targets is asked.
    assert_eq!(g.decide().kind, DecisionKind::Target);
    g.pick(Opt::Player(g.them));
    let d = g.decide();
    assert_eq!(index_of(&d, Opt::Player(g.them)), None, "{d:?}");
    g.pick(Opt::Player(g.me));
    if g.current().kind == DecisionKind::Target {
        choose_permanent(&mut g, bear);
    }
    // {X}{R}{R} with X 4 and two kicks is {6}{R}{R}.
    assert_eq!(tapped(&g), 8);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 16);
    assert_eq!(g.s.player(g.them).life(), 16);
    assert_eq!(g.s.object(bear).damage(), 4);
}

#[test]
fn an_illegal_target_leaves_the_others_all_of_x() {
    let mut g = game(10);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    cast_storm(&mut g, 3);
    g.pick(Opt::Number(1));
    choose_permanent(&mut g, bear);
    g.pick(Opt::Player(g.them));
    leaves(&mut g, bear);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 17);
}

#[test]
fn kicks_stop_where_the_targets_they_force_cant_be_paid_for() {
    let mut g = game(5);
    g.give(g.them, TAXER.name, Zone::Battlefield);
    cast_storm(&mut g, 1);
    // Two kicks would be {5}, but the third target is the taxer, which costs {2} more.
    assert_eq!(kicks(&mut g), [0, 1]);
}

#[test]
fn x_may_be_zero() {
    let mut g = game(2);
    cast_storm(&mut g, 0);
    g.pick(Opt::Player(g.them));
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 20);
}

#[test]
fn a_copy_has_every_target() {
    let mut g = game(10);
    cast_storm(&mut g, 2);
    g.pick(Opt::Number(1));
    g.pick(Opt::Player(g.them));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Player(g.me));
    }
    let storm = g.s.stack().last().expect("an entry").object();
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    g.pick(cast(twin));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(storm.expect("the Storm on the stack").slot);
    }
    // The Twin, then its copy, then the Storm.
    for _ in 0..3 {
        g.pass_both();
    }
    assert_eq!(g.s.player(g.them).life(), 16);
    assert_eq!(g.s.player(g.me).life(), 16);
}

#[test]
fn nobody_without_a_creature_can_be_chosen_nor_their_planeswalker() {
    let mut g = game(1);
    let blaze = g.give(g.me, BLAZE.name, Zone::Hand);
    assert!(!g.offers_cast(blaze), "nobody has a creature");

    let mine = g.give(g.me, WALKER.name, Zone::Battlefield);
    let theirs = g.give(g.them, WALKER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.them, CUB.name, Zone::Battlefield);
    g.pick(cast(blaze));
    let d = g.decide();
    assert_eq!(index_of(&d, Opt::Player(g.me)), None, "{d:?}");
    assert_eq!(offered(&d, mine), None, "{d:?}");
    assert!(index_of(&d, Opt::Player(g.them)).is_some(), "{d:?}");
    choose_permanent(&mut g, theirs);
    choose_permanent(&mut g, bear);
    // The planeswalker leaves, and the creature is still dealt damage.
    leaves(&mut g, theirs);
    g.pass_both();
    assert_eq!(g.s.object(bear).damage(), 1);
}

#[test]
fn a_creature_that_left_leaves_the_player_dealt_damage() {
    let mut g = game(1);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, CUB.name, Zone::Battlefield);
    let blaze = g.give(g.me, BLAZE.name, Zone::Hand);
    g.pick(cast(blaze));
    choose_permanent(&mut g, bear);
    leaves(&mut g, bear);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 19);
    assert_eq!(g.s.object(other).damage(), 0);
}

#[test]
fn an_animated_planeswalker_may_be_both_targets() {
    let mut g = game(1);
    let avatar = g.give(g.them, AVATAR.name, Zone::Battlefield);
    g.give(g.them, BEAR.name, Zone::Battlefield);
    let blaze = g.give(g.me, BLAZE.name, Zone::Hand);
    g.pick(cast(blaze));
    choose_permanent(&mut g, avatar);
    choose_permanent(&mut g, avatar);
    g.pass_both();
    assert_eq!(loyalty(&g, avatar), 2);
    assert_eq!(g.s.object(avatar).damage(), 2);
}
