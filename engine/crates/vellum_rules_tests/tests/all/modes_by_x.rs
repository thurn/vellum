//! Spells whose X decides whether the targets of a mode can be chosen, as "Choose one — Destroy X
//! target creatures" and "Destroy target creature with mana value X" do. The modes are announced
//! before X ([CR 601.2b]), so a mode is offered where some X leaves it targets and a cost that can
//! be paid, and only such an X can then be announced.
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b

use vellum_card::effect::build::{destroy, gain_life, target, you};
use vellum_card::filter::stat::mana_value_is_x;
use vellum_card::{
    Ability, CardDef, Effect, Face, Filter, ManaCost, Modal, Mode, ModeCount, TargetKind,
    TargetSpec, Types, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

const DESTROY_X: Mode = Mode::new(
    &destroy(target()),
    &[TargetSpec::exactly_x(
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    )],
);
const TAP_MANA_VALUE_X: Mode = Mode::new(
    &Effect::Tap(target()),
    &[TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_is_x(),
    ]))],
);
const GAIN: Mode = Mode::new(&gain_life(you(), 1), &[]);

const fn x_instant(abilities: &'static [Ability]) -> Face {
    Face {
        cost: ManaCost::X,
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities,
        ..Face::EMPTY
    }
}

/// {X}: "Choose one — • Destroy X target creatures. • Tap target creature with mana value X. • You
/// gain 1 life."
static ONE: CardDef = card(
    "Test One Mode",
    &[x_instant(&[Ability::modal(&Modal::choose_one(&[
        DESTROY_X,
        TAP_MANA_VALUE_X,
        GAIN,
    ]))])],
);

/// {X}: "Choose two —" of the same modes.
static TWO: CardDef = card(
    "Test Two Modes",
    &[x_instant(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[DESTROY_X, TAP_MANA_VALUE_X, GAIN],
    ))])],
);

const fn creature(cost: u8) -> Face {
    Face {
        cost: ManaCost::generic(cost),
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
}

static TWO_DROP: CardDef = card("Test Two Drop", &[creature(2)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &ONE, &TWO, &TWO_DROP]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test One Mode"),
    (2, "Test Two Modes"),
    (6, "Test Two Drop"),
];

/// `spell` in hand, with `lands` lands and `creatures` creatures of mana value 2 opposite.
fn board(spell: &CardDef, lands: usize, creatures: usize) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, spell.name, Zone::Hand);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let creatures = (0..creatures)
        .map(|_| g.give(g.them, TWO_DROP.name, Zone::Battlefield))
        .collect();
    (g, spell, creatures)
}

fn numbers(d: &Decision) -> Vec<u8> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

#[test]
fn x_targets_of_a_mode_limit_the_x_announced() {
    let (mut g, spell, creatures) = board(&ONE, 4, 2);
    g.pick(cast(spell));
    assert_eq!(numbers(&g.decide()), [0, 1, 2]);
    g.pick(Opt::Number(0));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(numbers(&d), [0, 1, 2], "two creatures, with four lands");
    g.pick(Opt::Number(2));
    while g.current().kind == DecisionKind::Target {
        g.choose(Choice::at(0));
    }
    g.pass_both();
    for creature in creatures {
        assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
    }
}

/// A mode without targets leaves X to the caster's mana.
#[test]
fn a_mode_without_x_targets_leaves_x_free() {
    let (mut g, spell, _) = board(&ONE, 4, 1);
    g.pick(cast(spell));
    g.pick(Opt::Number(2));
    assert_eq!(numbers(&g.decide()), [0, 1, 2, 3, 4]);
}

/// "Target creature with mana value X" has a target only for X=2, so the mode needs two lands.
#[test]
fn a_mode_is_offered_where_some_payable_x_gives_it_a_target() {
    let (mut g, spell, creatures) = board(&ONE, 1, 1);
    g.pick(cast(spell));
    assert_eq!(numbers(&g.decide()), [0, 2], "X can't be 2 with one land");

    let (mut enough, spell, _) = board(&ONE, 3, 1);
    enough.pick(cast(spell));
    assert_eq!(numbers(&enough.decide()), [0, 1, 2]);
    // X can only be 2, and there is one target, so neither is asked.
    enough.pick(Opt::Number(1));
    assert_eq!(enough.current().kind, DecisionKind::Priority);
    enough.pass_both();
    let tapped = |g: &Game| g.s.object(creatures[0]).is_tapped();
    assert!(tapped(&enough) && !tapped(&g));
}

/// One X serves both modes: with one creature of mana value 2, no X lets the spell destroy X
/// creatures and tap one with mana value X, and with two creatures an X of 2 does.
#[test]
fn modes_chosen_together_share_one_x() {
    let (mut g, spell, _) = board(&TWO, 4, 1);
    g.pick(cast(spell));
    g.pick(Opt::Number(0));
    // Only the last mode goes with the first, which leaves X to announce.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(numbers(&d), [0, 1]);

    let (mut g, spell, _) = board(&TWO, 4, 2);
    g.pick(cast(spell));
    g.pick(Opt::Number(0));
    assert_eq!(numbers(&g.decide()), [1, 2]);
    g.pick(Opt::Number(1));
    assert_ne!(g.current().kind, DecisionKind::X, "X can only be 2");
}
