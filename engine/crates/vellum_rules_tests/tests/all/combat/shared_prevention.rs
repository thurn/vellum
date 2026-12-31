//! Which attacker's damage a shield for the next time that a creature would deal damage prevents, where
//! several deal it at one time (see CR 615.7): the shielded player chooses, for each shield.

use vellum_card::effect::build::{prevent_next_damage, prevent_next_time_from};
use vellum_card::prelude::{
    Ability, CardDef, Cost, Face, Filter, Keywords, Players, Purpose, Recipients, Types, card,
};
use vellum_kernel::format::Format;
use vellum_kernel::state::{
    Continuous, Duration, Shield, ShieldFilter, ShieldLimit, ShieldScope, Subject,
};

use super::{Game, options};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, GameTable, Opt, Profile};

/// A creature of every type, "a creature of the chosen type" among them.
const SHIFTER: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(vellum_card::Subtypes::every(Types::CREATURE))
        .keywords(Keywords::CHANGELING)
};
static SMALL: CardDef = card("Test Small", &[SHIFTER.power_toughness(1, 1)]);
static MIDDLE: CardDef = card("Test Middle", &[SHIFTER.power_toughness(2, 2)]);
static BIG: CardDef = card("Test Big", &[SHIFTER.power_toughness(5, 5)]);
/// "Prevent the next 2 damage that would be dealt to you this turn" and "The next time a creature
/// would deal damage to you this turn, prevent that damage".
static SHIELDS: CardDef = card(
    "Test Shields",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .effect(&prevent_next_damage(Recipients::Players(Players::You), 2)),
            Ability::activated(Cost::NONE)
                .effect(&prevent_next_time_from(&Filter::Types(Types::CREATURE))),
        ])],
);
static CARDS: CardTable = CardTable::new(&[&SMALL, &MIDDLE, &BIG, &SHIELDS]);
const DECK: &Decklist = &[
    (10, SMALL.name),
    (10, MIDDLE.name),
    (10, BIG.name),
    (10, SHIELDS.name),
];

const NEXT_CREATURE: (ShieldLimit, ShieldFilter) =
    (ShieldLimit::NextTime, ShieldFilter::OfCreatureType(None));
const fn next(amount: u8) -> (ShieldLimit, ShieldFilter) {
    (ShieldLimit::Next(amount), ShieldFilter::Any)
}

/// Attacks with `attackers` a player with `shields`, up to the choice of the damage that the first
/// of them prevents, or the end of combat.
fn attack(
    shields: &[(ShieldLimit, ShieldFilter)],
    attackers: &[&CardDef],
) -> (Game, Vec<Slot>, Option<Decision>) {
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut g = Game::with_table(table, 1);
    let attackers: Vec<Slot> = (attackers.iter())
        .map(|card| g.put(g.attacker, card.name))
        .collect();
    g.pass_to_combat();
    for &(limit, filter) in shields {
        let shield = Shield {
            limit,
            scope: ShieldScope::To,
            filter,
        };
        let card = g.t.index_named(SHIELDS.name).unwrap();
        let effect = Continuous::Prevent(Subject::Player(g.defender()), shield);
        g.s.start_effect(card, effect, Duration::EndOfTurn).unwrap();
    }
    for &attacker in &attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    g.s.set_profile(Profile::EXACT);
    let asked = asked(&mut g);
    (g, attackers, asked)
}

/// Plays on until a player is asked which damage a shield prevents, or combat is over.
fn asked(g: &mut Game) -> Option<Decision> {
    while g.s.turn().step() < crate::facade::TurnStep::EndOfCombat {
        let d = g.decide();
        if d.kind == DecisionKind::ChooseObject {
            assert_eq!(
                (d.player, d.prompt.purpose),
                (g.defender(), Purpose::Choose)
            );
            return Some(d);
        }
        let offered = options(&d);
        let next = [Opt::Done, Opt::Pass]
            .into_iter()
            .find(|o| offered.contains(o));
        g.pick(d.kind, next.unwrap_or(offered[0]));
    }
    None
}

fn choose(g: &mut Game, attacker: Slot) -> Option<Decision> {
    g.pick(DecisionKind::ChooseObject, Opt::Object(attacker));
    asked(g)
}

#[test]
fn a_shield_for_the_next_time_prevents_the_damage_of_the_chosen_attacker() {
    for (at, life) in [(0, 20 - 5), (1, 20 - 1)] {
        let (mut g, attackers, asked) = attack(&[NEXT_CREATURE], &[&SMALL, &BIG]);
        assert_eq!(options(&asked.unwrap()).len(), 2);
        assert_eq!(choose(&mut g, attackers[at]), None);
        assert_eq!(g.life(g.defender()), life);
    }
}

/// Each shield is given an attacker of its own, whichever attacker's damage is replaced first.
#[test]
fn each_of_two_shields_may_be_given_another_attacker() {
    let (mut g, attackers, first) = attack(&[NEXT_CREATURE; 2], &[&SMALL, &MIDDLE, &BIG]);
    assert_eq!(options(&first.unwrap()).len(), 3);
    let second = choose(&mut g, attackers[2]).expect("the second shield");
    assert_eq!(options(&second).len(), 2);
    assert_eq!(choose(&mut g, attackers[1]), None);
    assert_eq!(g.life(g.defender()), 20 - 1);
}

#[test]
fn nothing_is_asked_where_the_shields_cover_all_of_the_damage_or_one_attacker_deals_it() {
    let (g, _, asked) = attack(&[next(3), next(1)], &[&MIDDLE, &MIDDLE]);
    assert_eq!((asked, g.life(g.defender())), (None, 20));
    let (g, _, asked) = attack(&[NEXT_CREATURE; 2], &[&SMALL, &BIG]);
    assert_eq!((asked, g.life(g.defender())), (None, 20));
    let (g, _, asked) = attack(&[next(2)], &[&BIG]);
    assert_eq!((asked, g.life(g.defender())), (None, 20 - 3));
}
