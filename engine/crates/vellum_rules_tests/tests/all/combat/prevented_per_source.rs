//! "If a creature would deal combat damage to you and/or one or more creatures you control, prevent X
//! of that damage" ([`vellum_card::Rewrite::PreventCountedPerSource`]): X of all that each creature
//! deals at one time, and which of its damage that is.

use vellum_card::prelude::{
    Ability, Amount, CardDef, CounterKind, DamageMatch, Face, Keywords, LayerSpec, Modification,
    Objects, Players, Protection, Purpose, Recipients, Replacement, Types, card, creature,
    creature_you_control, permanents,
};

use super::{Game, options};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, GameTable, Opt, Profile};
use vellum_kernel::format::Format;

static BY_A_CREATURE: DamageMatch = DamageMatch {
    source: creature(),
    to: Some(Recipients::Both(
        Players::You,
        permanents(creature_you_control()),
    )),
    combat: Some(true),
};
static COVER: CardDef = card(
    "Test Cover",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::prevents_counted_damage_of_each_source(
                &BY_A_CREATURE,
                &Amount::Counters(Objects::This, CounterKind::Age),
            ),
        )])],
);
const CREATURE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.types(Types::CREATURE)
};
static TRAMPLER: CardDef = card(
    "Test Trampler",
    &[CREATURE.power_toughness(6, 6).keywords(Keywords::TRAMPLE)],
);
static WALL: CardDef = card("Test Wall", &[CREATURE.power_toughness(0, 2)]);
/// "Protection from creatures"
static WARDED: CardDef = card(
    "Test Warded",
    &[CREATURE
        .power_toughness(0, 2)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(&creature()))],
        })])],
);
static TWIN: CardDef = card(
    "Test Twin",
    &[CREATURE
        .power_toughness(3, 3)
        .keywords(Keywords::DOUBLE_STRIKE)],
);

static CARDS: CardTable = CardTable::new(&[&COVER, &TRAMPLER, &WALL, &WARDED, &TWIN]);
const DECK: &Decklist = &[
    (10, COVER.name),
    (10, TRAMPLER.name),
    (10, WALL.name),
    (5, WARDED.name),
    (5, TWIN.name),
];

/// Attacks with `attackers` a player who has `covers`, each with that many age counters, and blocks
/// the first attacker with that player's Wall if `blocks`. Returns the game with the block made, the
/// Wall and the attackers.
fn attack(covers: &[u8], attackers: &[&CardDef], blocks: bool) -> (Game, Slot, Vec<Slot>) {
    attack_blocked_by(&WALL, covers, attackers, blocks)
}

/// [`attack`] of a player who has `wall` in place of the Wall.
fn attack_blocked_by(
    wall: &CardDef,
    covers: &[u8],
    attackers: &[&CardDef],
    blocks: bool,
) -> (Game, Slot, Vec<Slot>) {
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut g = Game::with_table(table, 1);
    for &ages in covers {
        let cover = g.put(g.defender(), COVER.name);
        let mut board = g.s.board();
        board.set_counters(cover, CounterKind::Age, ages).unwrap();
    }
    let wall = g.put(g.defender(), wall.name);
    let attackers: Vec<Slot> = (attackers.iter())
        .map(|card| g.put(g.attacker, card.name))
        .collect();
    g.pass_to_combat();
    for &attacker in &attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    g.s.set_profile(Profile::EXACT);
    while g.decide().kind != DecisionKind::Blocker {
        let d = g.decide();
        let next = if d.kind == DecisionKind::Attacker {
            Opt::Done
        } else {
            Opt::Pass
        };
        g.pick(d.kind, next);
    }
    if blocks {
        g.pick(DecisionKind::Blocker, Opt::Block(wall));
    }
    (g, wall, attackers)
}

/// Plays on until the prevention asks what it protects first, or combat is over.
fn protects(g: &mut Game) -> Option<Decision> {
    while g.s.turn().step() < crate::facade::TurnStep::EndOfCombat {
        let d = g.decide();
        if d.kind == DecisionKind::ChooseObject {
            assert_eq!(
                (d.player, d.prompt.purpose),
                (g.defender(), Purpose::Choose)
            );
            return Some(d);
        }
        let options = options(&d);
        let next = if options.contains(&Opt::Pass) {
            Opt::Pass
        } else {
            options[0]
        };
        g.pick(d.kind, next);
    }
    None
}

#[test]
fn what_each_creature_deals_is_less_by_x_once() {
    let (mut g, _, _) = attack(&[2], &[&TRAMPLER, &TRAMPLER], false);
    assert_eq!(protects(&mut g), None, "one recipient each");
    assert_eq!(g.life(g.defender()), 20 - 4 - 4);
}

/// The Wall is dealt 2 and the player 4, of which 3 in all is prevented.
#[test]
fn the_controller_picks_which_of_one_creatures_damage_is_prevented_first() {
    let (mut g, wall, _) = attack(&[3], &[&TRAMPLER], true);
    let you = g.defender();
    let d = protects(&mut g).unwrap();
    assert_eq!(options(&d).len(), 2);
    g.pick(DecisionKind::ChooseObject, Opt::Object(wall));
    assert_eq!(protects(&mut g), None);
    assert_eq!((g.life(you), g.on_battlefield(wall)), (20 - 3, true));

    let (mut g, wall, _) = attack(&[3], &[&TRAMPLER], true);
    protects(&mut g).unwrap();
    g.pick(DecisionKind::ChooseObject, Opt::Player(you));
    assert_eq!(protects(&mut g), None);
    assert_eq!((g.life(you), g.on_battlefield(wall)), (20 - 1, false));
}

#[test]
fn two_of_them_prevent_twice_as_much_and_nothing_is_asked_where_all_is_prevented() {
    let (mut g, wall, _) = attack(&[3, 3], &[&TRAMPLER], true);
    assert_eq!(protects(&mut g), None);
    assert_eq!((g.life(g.defender()), g.on_battlefield(wall)), (20, true));

    let (mut g, _, _) = attack(&[1, 2], &[&TRAMPLER], false);
    assert_eq!(protects(&mut g), None);
    assert_eq!(g.life(g.defender()), 20 - 3);
}

/// A blocker that is dealt nothing anyway is not offered: the 2 to the other is all prevented.
#[test]
fn a_protected_creature_needs_no_prevention() {
    let (mut g, _, _) = attack(&[2], &[&TRAMPLER], true);
    assert_eq!(options(&protects(&mut g).unwrap()).len(), 2);
    let (mut g, _, _) = attack_blocked_by(&WARDED, &[2], &[&TRAMPLER], true);
    assert_eq!(protects(&mut g), None);
    assert_eq!(g.life(g.defender()), 20 - 2);
}

/// The two combat damage steps are two times: X is prevented in each.
#[test]
fn each_damage_step_counts_anew() {
    let (mut g, _, _) = attack(&[1], &[&TWIN], false);
    assert_eq!(protects(&mut g), None);
    assert_eq!(g.life(g.defender()), 20 - 2 - 2);
}

/// Only the damage to the controller and their creatures is prevented.
#[test]
fn what_their_own_creatures_deal_to_the_attacker_is_not_prevented() {
    let (mut g, wall, attackers) = attack(&[0], &[&TRAMPLER], true);
    assert_eq!(protects(&mut g), None, "no counters prevent nothing");
    assert_eq!((g.life(g.defender()), g.on_battlefield(wall)), (16, false));
    assert_eq!(g.s.object(attackers[0]).damage(), 0);
}
