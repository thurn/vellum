//! "Each spell you cast costs {1} less to cast for each of the chosen colors it is"
//! ([`SpellCost::LessPerChosenColor`]), with test-only spells of no, one, two and three colors.

use vellum_card::prelude::*;
use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::state::Zone as In;
use crate::facade::{CardTable, Decklist, Profile};

/// Seal of the Guildpact.
static SEAL: CardDef = card(
    "Test Seal",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoColors)),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::LessPerChosenColor,
            )),
        ])],
);

/// An artifact of `colors` that costs `cost`.
macro_rules! spell {
    ($name:literal, $cost:literal, $colors:expr) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(mana($cost))
                .colors($colors)
                .types(Types::ARTIFACT)],
        )
    };
}

static GRAY: CardDef = spell!("Test Gray", "{4}", Colors::NONE);
static RED: CardDef = spell!("Test Red", "{4}", Colors::RED);
static GOLD: CardDef = spell!("Test Gold", "{4}", Colors::RED.union(Colors::GREEN));
static SHARD: CardDef = spell!(
    "Test Shard",
    "{4}",
    Colors::RED.union(Colors::GREEN).union(Colors::BLACK)
);
/// {1}{W}, white and red: only the {1} can be taken off.
static PLEDGE: CardDef = spell!("Test Pledge", "{1}{W}", Colors::WHITE.union(Colors::RED));

static CARDS: CardTable = CardTable::new(&[&SEAL, &GRAY, &RED, &GOLD, &SHARD, &PLEDGE, &LAND]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (12, "Test Seal"),
    (5, "Test Gray"),
    (5, "Test Red"),
    (6, "Test Gold"),
    (6, "Test Shard"),
    (6, "Test Pledge"),
];

/// A game in which `me` has `count` lands and a Seal for each of `chosen`, which chose those colors.
fn game(chosen: &[Colors], count: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..count {
        g.give(g.me, LAND.name, In::Battlefield);
    }
    for &colors in chosen {
        let seal = g.give(g.me, SEAL.name, In::Battlefield);
        g.s.link_chosen(seal, ChosenValue::Color(colors)).unwrap();
    }
    g
}

fn offered(g: &mut Game, player: Seat, name: &str) -> bool {
    let spell = g.give(player, name, In::Hand);
    g.offers_cast(spell)
}

/// Whether `name` can be cast with `count` lands.
fn castable(name: &str, chosen: &[Colors], count: usize) -> bool {
    let mut g = game(chosen, count);
    let me = g.me;
    offered(&mut g, me, name)
}

const GRUUL: Colors = Colors::RED.union(Colors::GREEN);

#[test]
fn a_spell_costs_one_less_for_each_chosen_color_it_is() {
    for (name, cost) in [
        (GRAY.name, 4),
        (RED.name, 3),
        (GOLD.name, 2),
        (SHARD.name, 2),
    ] {
        assert!(castable(name, &[GRUUL], cost), "{name}");
        assert!(!castable(name, &[GRUUL], cost - 1), "{name}");
    }
}

/// The reduction is of generic mana alone (see CR 118.7a).
#[test]
fn colored_mana_is_still_paid() {
    let boros = Colors::WHITE.union(Colors::RED);
    assert!(castable(PLEDGE.name, &[boros], 1));
    assert!(!castable(PLEDGE.name, &[boros, boros], 0));
}

/// Each permanent reads its own choice, and one that chose no color takes nothing off.
#[test]
fn each_permanent_reads_its_own_colors() {
    let azorius = Colors::WHITE.union(Colors::BLUE);
    assert!(castable(GOLD.name, &[GRUUL, GRUUL], 0));
    assert!(castable(GOLD.name, &[GRUUL, azorius], 2));
    assert!(!castable(GOLD.name, &[GRUUL, azorius], 1));
    assert!(!castable(GOLD.name, &[Colors::NONE], 3));
}

/// The cost paid is the one offered, also with more permanents than the cost cache holds.
#[test]
fn the_reduced_cost_is_the_one_paid() {
    for seals in [1, 9] {
        let mut g = game(&vec![Colors::RED.union(Colors::BLUE); seals], 3);
        let red = g.give(g.me, RED.name, In::Hand);
        g.pick(cast(red));
        g.pass_both();
        assert_eq!(g.s.object(red).zone(), In::Battlefield);
        let left = 3 - 4usize.saturating_sub(seals);
        let untapped = (g.s.battlefield().iter())
            .filter(|&&slot| !g.s.object(slot).is_tapped() && g.s.name(&g.t, slot) == LAND.name)
            .count();
        assert_eq!(untapped, left);
    }
}

/// Only the spells of the permanent's controller cost less, and the colors stay as they were
/// chosen when another player gains control of it.
#[test]
fn the_new_controller_of_a_stolen_permanent_pays_less() {
    let mut g = game(&[GRUUL], 0);
    let (me, them) = (g.me, g.them);
    for _ in 0..2 {
        g.give(them, LAND.name, In::Battlefield);
    }
    g.main(them);
    // One card for both questions: identical cards in a hand are offered once.
    let gold = g.give(them, GOLD.name, In::Hand);
    assert!(!g.offers_cast(gold), "an opponent's Seal");
    let seal = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.controller(slot) == me)
        .unwrap();
    g.s.board().set_controller(seal, them);
    assert!(g.offers_cast(gold), "their own");
}
