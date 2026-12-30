//! "The total power of [creatures] that died this turn" (`Tally::PowerDied`), a creature gained and
//! attacking its former controller (`CombatEffect::AttackAfterControl`), and "whenever a creature
//! deals combat damage to its owner" (`Trigger::combat_damage_to_owner`).

use vellum_card::prelude::*;
use vellum_card::{CombatEffect, KeywordEffect, SpecIx};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::{AttackTarget, Zone};
use crate::facade::{CardTable, Opt, Profile};

static CREATURES: Filter = Filter::Types(Types::CREATURE);

const fn body(name: &'static str, faces: &'static [Face]) -> CardDef {
    card(name, faces)
}

static TWO: CardDef = body(
    "Test Two",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
/// A creature with power -3.
static BELOW: CardDef = body(
    "Test Below",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(-3, 3)],
);
static FIVE: CardDef = body(
    "Test Five",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(5, 5)],
);
/// "Destroy all creatures. You gain life equal to the total power of creatures that died this
/// turn."
static HARVEST: CardDef = card(
    "Test Harvest",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            destroy(permanents(CREATURES)),
            Effect::GainLife {
                player: Players::You,
                amount: Amount::PowerDiedThisTurn(&CREATURES),
            },
        ]))])],
);
/// "Gain control of target creature until end of turn. If you gain control of a creature this way,
/// tap it, and it's attacking target player."
static PRESS: CardDef = card(
    "Test Press",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::player()])
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::AttackAfterControl {
                    creatures: target(),
                    player: Players::Target(SpecIx::new(1)),
                })),
            ]))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &TWO, &BELOW, &FIVE, &HARVEST, &PRESS]);
const DECK: &[(u8, &str)] = &[
    (24, "Test Land"),
    (4, "Test Two"),
    (4, "Test Below"),
    (4, "Test Five"),
    (4, "Test Harvest"),
    (4, "Test Press"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// `g.me` casts the harvest, which resolves, and the life they gain is returned.
fn harvest(g: &mut Game) -> i64 {
    let me = g.me;
    let before = i64::from(g.s.player(me).life());
    let spell = g.give(me, HARVEST.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    i64::from(g.s.player(me).life()) - before
}

/// `g.me` casts the press on the only creature, which is to attack `g.them`, and it resolves.
fn press(g: &mut Game) {
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, PRESS.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();
}

/// Every player's creatures count, those that died earlier in the turn included, and a power below
/// zero lowers the total.
#[test]
fn the_power_of_what_died_adds_up_over_the_turn_and_both_players() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, TWO.name, Zone::Battlefield);
    g.give(them, FIVE.name, Zone::Battlefield);
    assert_eq!(harvest(&mut g), 7);
    g.give(them, BELOW.name, Zone::Battlefield);
    assert_eq!(harvest(&mut g), 4, "seven less three");
    g.give(me, BELOW.name, Zone::Battlefield);
    g.give(me, BELOW.name, Zone::Battlefield);
    assert_eq!(harvest(&mut g), 0, "nobody gains negative life");
}

#[test]
fn the_power_of_what_died_last_turn_does_not_count() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, FIVE.name, Zone::Battlefield);
    assert_eq!(harvest(&mut g), 5);
    super::hexproof_stun::advance(&mut g, them, TurnStep::PrecombatMain);
    super::hexproof_stun::advance(&mut g, me, TurnStep::PrecombatMain);
    g.give(me, TWO.name, Zone::Battlefield);
    assert_eq!(harvest(&mut g), 2);
}

/// Outside combat there is no attacking player, so the creature is only taken and tapped.
#[test]
fn a_creature_taken_outside_combat_is_tapped_and_attacks_nobody() {
    let mut g = game();
    let creature = g.give(g.them, TWO.name, Zone::Battlefield);
    press(&mut g);
    let object = g.s.object(creature);
    assert_eq!(g.s.controller(creature), g.me);
    assert!(object.is_tapped());
    assert_eq!(object.attack_target(), None::<AttackTarget>);
}

/// A player told to attack themselves had the creature already, so they gain control of nothing.
#[test]
fn a_creature_its_controller_already_had_is_not_tapped() {
    let mut g = game();
    let me = g.me;
    let creature = g.give(me, TWO.name, Zone::Battlefield);
    let spell = g.give(me, PRESS.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Player(me));
    g.pass_both();
    assert!(!g.s.object(creature).is_tapped());
}
