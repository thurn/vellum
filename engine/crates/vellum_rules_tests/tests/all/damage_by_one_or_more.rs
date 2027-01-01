//! "Whenever one or more creatures you control deal damage to a player"
//! ([`Trigger::deals_damage_to`] with `batched`): once for each player dealt damage in one event,
//! combat damage or not, however many creatures deal it (see CR 603.2c).

use vellum_card::DamageInstruction;
use vellum_card::effect::build::{creature, gain_life, permanents, you, yours};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{
    Ability, Amount, CardDef, Effect, Face, Keywords, Players, Recipients, Subject, Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, TurnStep, next,
};

const YOUR_CREATURES: Filter = Filter::All(&[creature(), yours()]);

/// "Whenever one or more creatures you control deal damage to a player, you gain 10 life."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const {
                Trigger::deals_damage_to(Subject::A(YOUR_CREATURES), Players::EachPlayer, false)
                    .batched()
            },
        )
        .effect(&gain_life(you(), 10))])],
);

const fn a_creature(name: &'static str, faces: &'static [Face]) -> CardDef {
    vellum_card::definition::card(name, faces)
}

const TWO_TWO: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    ..Face::EMPTY
};
static BEAR: CardDef = a_creature("Test Bear", &[TWO_TWO]);
static KNIGHT: CardDef = a_creature(
    "Test Knight",
    &[Face {
        keywords: Keywords::FIRST_STRIKE,
        ..TWO_TWO
    }],
);

/// "Each creature you control deals 1 damage to each [player]."
const fn volley(players: &'static Recipients) -> Effect {
    Effect::Damage(DamageInstruction::DealDamageFrom {
        from: permanents(YOUR_CREATURES),
        to: players,
        amount: Amount::Fixed(1),
    })
}

const SORCERY: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};
const AT_EACH: Effect = volley(&Recipients::Players(Players::EachPlayer));
const TWICE: Effect = Effect::Sequence(&[
    volley(&Recipients::Players(Players::EachOpponent)),
    volley(&Recipients::Players(Players::EachOpponent)),
]);
static VOLLEY: CardDef = vellum_card::definition::card(
    "Test Volley",
    &[SORCERY.abilities(&[Ability::spell().effect(&AT_EACH)])],
);
static TWO_VOLLEYS: CardDef = vellum_card::definition::card(
    "Test Two Volleys",
    &[SORCERY.abilities(&[Ability::spell().effect(&TWICE)])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WATCHER, &BEAR, &KNIGHT, &VOLLEY, &TWO_VOLLEYS]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, WATCHER.name),
    (4, BEAR.name),
    (2, KNIGHT.name),
    (1, VOLLEY.name),
    (1, TWO_VOLLEYS.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    mine(&mut g, &WATCHER);
    g
}

fn mine(g: &mut Game, card: &CardDef) -> Slot {
    g.give(g.me, card.name, Zone::Battlefield)
}

/// Attacks with every creature this turn, unblocked, and plays on until the combat and what it
/// triggered are over.
fn attack_with_all(g: &mut Game) {
    let turn = g.s.turn().number();
    loop {
        let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
            panic!("the game goes on");
        };
        if g.s.turn().number() != turn || g.s.turn().step() == TurnStep::PostcombatMain {
            return;
        }
        let attacker = (0..d.len() as u16).map(Choice).find(|&c| {
            d.kind == DecisionKind::Attacker
                && matches!(d.candidates.option(c), Some(Opt::Attack { .. }))
        });
        match (d.kind, attacker) {
            (_, Some(attacker)) => g.choose(attacker),
            (DecisionKind::Attacker | DecisionKind::Blocker, None) => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

/// Casts `card` from the starting player's hand and resolves it and what it triggers.
fn resolve_spell(g: &mut Game, card: &CardDef) {
    let spell = g.give(g.me, card.name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(spell));
    resolve_all(&g.t, &mut g.s, &mut g.x);
}

#[test]
fn two_attackers_that_damage_one_player_trigger_it_once() {
    let mut g = game();
    mine(&mut g, &BEAR);
    mine(&mut g, &BEAR);
    attack_with_all(&mut g);
    assert_eq!(g.s.player(g.them).life(), 16);
    assert_eq!(g.s.player(g.me).life(), 30);
}

#[test]
fn first_strike_damage_and_regular_damage_trigger_it_once_each() {
    let mut g = game();
    mine(&mut g, &BEAR);
    mine(&mut g, &KNIGHT);
    attack_with_all(&mut g);
    assert_eq!(g.s.player(g.them).life(), 16);
    assert_eq!(g.s.player(g.me).life(), 40);
}

#[test]
fn creatures_that_damage_both_players_at_once_trigger_it_once_for_each_player() {
    let mut g = game();
    mine(&mut g, &BEAR);
    mine(&mut g, &BEAR);
    resolve_spell(&mut g, &VOLLEY);
    assert_eq!(g.s.player(g.them).life(), 18);
    assert_eq!(g.s.player(g.me).life(), 20 - 2 + 20);
}

#[test]
fn two_instructions_that_damage_a_player_trigger_it_twice() {
    let mut g = game();
    mine(&mut g, &BEAR);
    mine(&mut g, &BEAR);
    resolve_spell(&mut g, &TWO_VOLLEYS);
    assert_eq!(g.s.player(g.them).life(), 16);
    assert_eq!(g.s.player(g.me).life(), 40);
}

#[test]
fn two_permanents_with_the_ability_each_trigger() {
    let mut g = game();
    mine(&mut g, &WATCHER);
    mine(&mut g, &BEAR);
    mine(&mut g, &BEAR);
    attack_with_all(&mut g);
    assert_eq!(g.s.player(g.me).life(), 40);
}

#[test]
fn creatures_of_another_player_do_not_trigger_it() {
    let mut g = game();
    g.give(g.them, BEAR.name, Zone::Battlefield);
    resolve_spell(&mut g, &VOLLEY);
    assert_eq!(g.s.player(g.me).life(), 20);
}
