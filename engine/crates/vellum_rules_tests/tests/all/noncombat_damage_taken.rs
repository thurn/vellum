//! "This spell costs {X} less to cast, where X is the total amount of noncombat damage dealt to your
//! opponents this turn" ([`Tally::NoncombatDamageTaken`]): damage from any player's source counts,
//! combat damage and damage to the caster do not, and the turn's end forgets it.

use vellum_card::effect::build::each_opponent;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Effect, Face, Players, Recipients, RuleChange, Span, Tally, Types,
    card, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::{Count, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

/// "This spell costs {X} less to cast, where X is the total amount of noncombat damage dealt to your
/// opponents this turn."
static CHEAPER: CardDef = card(
    "Test Cheaper",
    &[Face::EMPTY
        .cost(mana("{5}"))
        .types(Types::CREATURE)
        .power_toughness(6, 6)
        .abilities(&[Ability::rule_change(&RuleChange::costs_less_for_each(
            &const {
                Amount::Tally(
                    Players::EachOpponent,
                    Tally::NoncombatDamageTaken,
                    Span::ThisTurn,
                )
            },
        ))
        .on_the_stack()])],
);

const fn burn(name: &'static str, face: &'static [Face]) -> CardDef {
    card(name, face)
}

/// "Test Bolt deals 3 damage to each opponent."
static BOLT: CardDef = burn(
    "Test Bolt",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(3),
        })])],
);

/// "Test Quake deals 2 damage to each player."
static QUAKE: CardDef = burn(
    "Test Quake",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Players(Players::EachPlayer),
            amount: Amount::Fixed(2),
        })])],
);

static BRUTE: CardDef = card(
    "Test Brute",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(5, 5)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &CHEAPER, &BOLT, &QUAKE, &BRUTE]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Cheaper"),
    (4, "Test Bolt"),
    (4, "Test Quake"),
    (4, "Test Brute"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

#[test]
fn the_cost_falls_by_the_noncombat_damage_dealt_to_opponents() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let cheaper = g.give(me, "Test Cheaper", Zone::Hand);
    let bolt = g.give(me, "Test Bolt", Zone::Hand);
    let quake = g.give(me, "Test Quake", Zone::Hand);
    assert!(!g.offers_cast(cheaper));
    g.pick(cast(bolt));
    g.pass_both();
    assert!(!g.offers_cast(cheaper));
    // Three and two make five, and the two dealt to its caster don't count.
    g.pick(cast(quake));
    g.pass_both();
    let taken = |g: &Game, player| {
        g.s.tallied(&g.t, Tally::NoncombatDamageTaken, Span::ThisTurn, player)
    };
    assert_eq!((taken(&g, me), taken(&g, them)), (2, 5));
    assert!(g.offers_cast(cheaper));
}

#[test]
fn combat_damage_is_not_counted() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let cheaper = g.give(me, "Test Cheaper", Zone::Hand);
    // A free instant, so that priority is asked for in each step.
    g.give(me, "Test Quake", Zone::Hand);
    g.give(me, "Test Brute", Zone::Battlefield);
    while g.s.turn().step() != TurnStep::PostcombatMain {
        let d = g.decide();
        let attack = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Attack { .. })));
        if d.kind == DecisionKind::Attacker && attack.is_none() {
            g.pick(Opt::Done);
        } else {
            g.choose(attack.unwrap_or(Choice(0)));
        }
    }
    assert_eq!(
        g.s.counted(&g.t, Count::NoncombatDamageTaken, Span::ThisTurn, them),
        0
    );
    assert!(g.s.player(them).life() < g.s.player(me).life());
    assert!(!g.offers_cast(cheaper));
}
