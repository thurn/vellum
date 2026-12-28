//! "You may pay {0} rather than pay the power-up cost of the first power-up ability you activate
//! during each of your turns." ([`CostedAbilities::FirstPowerUpFree`]), and what else is added to
//! and taken off the cost of a power-up ability.
//!
//! [`CostedAbilities::FirstPowerUpFree`]: vellum_card::CostedAbilities::FirstPowerUpFree

use vellum_card::prelude::*;
use vellum_card::{AbilityCost, AbilitySources, CostedAbilities};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::Tracker;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const GAINS: Effect = gain_life(you(), 5);

/// "You may pay {0} rather than pay the power-up cost of the first power-up ability you activate
/// during each of your turns."
static OFFER: CardDef = card(
    "Test Offer",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost::FIRST_POWER_UP_FREE,
        ))])],
);

/// "Activated abilities of creatures cost {2} more to activate."
static TAX: CardDef = card(
    "Test Tax",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::Types(Types::CREATURE)),
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: None,
            },
        ))])],
);

/// "Power-up — {3}: You gain 5 life.", on a {2} creature.
static MANA: CardDef = card(
    "Test Mana Power-Up",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
            .effect(&GAINS)
            .power_up()])],
);

/// "Power-up — Pay 2 life: You gain 5 life.", on a {2} creature.
static LIFE: CardDef = card(
    "Test Life Power-Up",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::of(
            vellum_card::ManaCost::NONE,
            &[CostPart::Life(2)],
        ))
        .effect(&GAINS)
        .power_up()])],
);

/// "Power-up — {X}: You gain X life.", on a {2} creature.
static WITH_X: CardDef = card(
    "Test X Power-Up",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::mana(mana("{X}")))
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::X,
            })
            .power_up()])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &OFFER, &TAX, &MANA, &LIFE, &WITH_X]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (4, OFFER.name),
    (4, TAX.name),
    (4, MANA.name),
    (4, LIFE.name),
    (4, WITH_X.name),
];

/// A game with `lands` lands of mine and one permanent of each of `cards`.
fn with<const N: usize>(lands: usize, cards: [&CardDef; N]) -> (Game, [Slot; N]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let slots = cards.map(|card| g.give(g.me, card.name, Zone::Battlefield));
    (g, slots)
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, activate(slot)).is_some()
}

fn entered_this_turn(g: &mut Game, slot: Slot) {
    let permanent = g.s.permanent_at(slot).unwrap();
    g.s.track(&g.t, Tracker::EnteredThisTurn, permanent);
}

fn life(g: &Game) -> i64 {
    use vellum_kernel::Number as _;
    g.s.player(g.me).life().to_i64()
}

#[test]
fn the_first_of_each_turn_is_free_with_two_offers_too() {
    let (mut g, [_, _, first, second, third]) = with(0, [&OFFER, &OFFER, &MANA, &MANA, &MANA]);
    g.pick(activate(first));
    // The first has been activated before it resolves.
    assert!(!offers(&mut g, second));
    g.pass_both();
    assert_eq!(life(&g), 25);
    assert!(!offers(&mut g, second));
    // A new turn of the same player, as an extra turn is, has a first one of its own.
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(!offers(&mut g, first), "once for the object");
    g.pick(activate(second));
    assert!(!offers(&mut g, third));
}

#[test]
fn one_activated_before_the_offer_arrived_was_the_first() {
    let (mut g, [first, second]) = with(3, [&MANA, &MANA]);
    g.pick(activate(first));
    g.pass_both();
    g.give(g.me, OFFER.name, Zone::Battlefield);
    assert!(!offers(&mut g, second));
}

/// Paying {0} is a choice, and the ability whose cost was paid instead was still the first.
#[test]
fn a_cost_of_life_may_be_paid_instead_and_uses_the_first() {
    let (mut g, [_, creature, second]) = with(0, [&OFFER, &LIFE, &MANA]);
    g.pick(activate(creature));
    assert_eq!(g.current().prompt.purpose, vellum_card::Purpose::CostChoice);
    g.pick(Opt::Number(1));
    assert_eq!(life(&g), 18);
    g.pass_both();
    assert!(!offers(&mut g, second));

    let (mut g, [_, creature]) = with(0, [&OFFER, &LIFE]);
    g.pick(activate(creature));
    g.pick(Opt::Number(0));
    assert_eq!(life(&g), 20);
}

/// {0} makes X 0 (see CR 107.3b), so a larger X is paid for.
#[test]
fn the_choice_of_x_says_whether_nothing_is_paid() {
    let (mut g, [_, creature]) = with(2, [&OFFER, &WITH_X]);
    g.pick(activate(creature));
    assert_eq!(g.current().len(), 3);
    g.pick(Opt::Number(2));
    g.pass_both();
    assert_eq!(life(&g), 22);
}

/// An increase is added to {0}, and what the creature's mana cost takes off is subtracted after it
/// (see CR 118.9d and CR 601.2f): {0} and {2} more, less {2}.
#[test]
fn an_increase_is_added_to_nothing_and_reduced_the_turn_the_creature_entered() {
    let (mut g, [_, _, creature]) = with(1, [&OFFER, &TAX, &MANA]);
    assert!(!offers(&mut g, creature));
    entered_this_turn(&mut g, creature);
    g.pick(activate(creature));
    g.pass_both();
    assert_eq!(life(&g), 25);
}

/// The generic mana of X is generic mana of the cost (see CR 107.4b), so the creature's mana cost
/// takes it off: an X of 3 costs {1}.
#[test]
fn the_mana_cost_reduces_x_the_turn_the_creature_entered() {
    let (mut g, [creature]) = with(1, [&WITH_X]);
    entered_this_turn(&mut g, creature);
    g.pick(activate(creature));
    g.pick(Opt::Number(3));
    g.pass_both();
    assert_eq!(life(&g), 23);
}
