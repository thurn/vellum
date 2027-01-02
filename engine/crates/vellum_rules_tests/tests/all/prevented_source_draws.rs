//! "If a source would deal damage to this creature, prevent that damage. The source's controller
//! draws cards equal to the damage prevented this way." ([`Rewrite::PreventAndSourceControllerDraws`],
//! [CR 615.5]): "Some prevention effects also include an additional effect, which may refer to the
//! amount of damage that was prevented."
//!
//! [`Rewrite::PreventAndSourceControllerDraws`]: vellum_card::Rewrite::PreventAndSourceControllerDraws
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::permanents;
use vellum_card::prelude::{
    DamageMatch, Filter, Governed, Keywords, ManaCost, Recipients, RuleChange, When, card,
};
use vellum_card::{Amount, DamageInstruction, Effect, Replacement, Trigger};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, TurnStep, next,
};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn creature(power: i8, toughness: i8, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const fn free_sorcery(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        abilities,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
}

static SWAN: CardDef = card(
    "Test Swan",
    &[creature(
        4,
        3,
        &[Ability::replacing(
            &Replacement::prevents_damage_and_source_controller_draws(),
        )],
    )],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2, &[])]);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
static WITHERER: CardDef = card(
    "Test Witherer",
    &[Face {
        keywords: Keywords::WITHER,
        ..creature(2, 2, &[])
    }],
);
/// "When this creature dies, it deals 1 damage to each creature."
static STINGER: CardDef = card(
    "Test Stinger",
    &[creature(
        1,
        1,
        &[
            Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(CREATURE)),
                amount: Amount::Fixed(1),
            }),
        ],
    )],
);
/// "This deals 2 damage to each creature."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[free_sorcery(&[Ability::spell().effect(
        &Effect::DealDamage {
            to: Recipients::Permanents(permanents(CREATURE)),
            amount: Amount::Fixed(2),
        },
    )])],
);
/// "Each creature deals damage equal to its power to each creature."
static BRAWL: CardDef = card(
    "Test Brawl",
    &[free_sorcery(&[Ability::spell().effect(&Effect::Damage(
        DamageInstruction::DealDamageFrom {
            from: permanents(CREATURE),
            to: &Recipients::Permanents(permanents(CREATURE)),
            amount: Amount::Fixed(1),
        },
    ))])],
);
/// "If a source would deal damage to a permanent or player, it deals double that damage instead."
static FURNACE: CardDef = card(
    "Test Furnace",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_damage(2),
    )])],
);
/// "If a source would deal damage to a creature, prevent 1 of that damage."
static WARD: CardDef = card(
    "Test Ward",
    &[enchantment(&[Ability::replacing(
        &Replacement::prevents_some_damage(
            &DamageMatch {
                to: Some(Recipients::Permanents(permanents(CREATURE))),
                ..DamageMatch::ANY
            },
            1,
        ),
    )])],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamage { combat_only: false },
        when: When::Never,
    })])],
);

/// A creature that enters with a shield counter, so the game's table reads shield counters.
static PROTECTOR: CardDef = card(
    "Test Protector",
    &[creature(
        1,
        4,
        &[Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        ))],
    )],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SWAN,
    &BEAR,
    &OGRE,
    &WITHERER,
    &STINGER,
    &SWEEP,
    &BRAWL,
    &FURNACE,
    &WARD,
    &UNPREVENTABLE,
    &PROTECTOR,
]);
const DECK: &Decklist = &[
    (29, LAND.name),
    (2, SWAN.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (1, WITHERER.name),
    (1, STINGER.name),
    (1, SWEEP.name),
    (1, BRAWL.name),
    (1, FURNACE.name),
    (1, WARD.name),
    (1, UNPREVENTABLE.name),
    (1, PROTECTOR.name),
];

/// A game in which the other player controls a Test Swan, and its slot.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let swan = g.give(g.them, SWAN.name, Zone::Battlefield);
    (g, swan)
}

fn library(g: &Game, player: Seat) -> usize {
    g.s.library(player).len()
}

/// How many cards the starting player and the other player drew since `before`.
fn drew(g: &Game, before: [usize; 2]) -> [usize; 2] {
    [before[0] - library(g, g.me), before[1] - library(g, g.them)]
}

fn libraries(g: &Game) -> [usize; 2] {
    [library(g, g.me), library(g, g.them)]
}

/// Deals `amount` damage to the permanent `to` outside combat, as an effect does, and returns how
/// much was dealt.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) -> u8 {
    let source = g.s.object_ref(source);
    let to = Recipient::Permanent(g.s.object_ref(to));
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

/// Casts the sorcery `name` of the starting player's and passes until it and what it triggers have
/// resolved.
fn resolve(g: &mut Game, name: &str) -> [usize; 2] {
    let spell = g.give(g.me, name, Zone::Hand);
    let before = libraries(g);
    g.pick(cast(spell));
    while !(g.s.stack().is_empty() && g.s.triggers().is_empty()) {
        g.choose(Choice(0));
    }
    drew(g, before)
}

/// The starting player attacks with `attackers` and the Swan blocks the first. `first` is the
/// object chosen when an order of replacements is asked. Returns who drew how much in combat.
fn blocked_by_the_swan(
    g: &mut Game,
    swan: Slot,
    attacker: Slot,
    first: Option<Slot>,
) -> [usize; 2] {
    g.at(g.me, TurnStep::BeginningOfCombat);
    let before = libraries(g);
    let (mut declared, mut blocked) = (false, false);
    loop {
        let d = g.decide();
        if g.s.turn().step() > TurnStep::CombatDamage {
            return drew(g, before);
        }
        match d.kind {
            DecisionKind::Attacker if !declared => {
                declared = true;
                g.pick(Opt::attack(attacker));
            }
            DecisionKind::Blocker if !blocked => {
                blocked = true;
                g.pick(Opt::Block(swan));
            }
            DecisionKind::Attacker | DecisionKind::Blocker => g.pick(Opt::Done),
            DecisionKind::ChooseObject => {
                g.pick(Opt::Object(first.expect("an order of replacements")));
            }
            _ => g.choose(Choice(0)),
        }
    }
}

#[test]
fn only_a_game_with_the_ability_records_who_controlled_a_source() {
    const PLAIN: &Decklist = &[(40, LAND.name), (4, OGRE.name)];
    let (g, _) = game();
    assert!(g.t.can(Capability::RecordsDamageSources));
    let g = Game::with(&CARDS, PLAIN, Profile::EXACT);
    assert!(!g.t.can(Capability::RecordsDamageSources));
}

/// The controller of a permanent draws, whoever controls the Swan, and so does the owner of a card
/// that has no controller. Damage of 0 is no damage.
#[test]
fn the_sources_controller_or_owner_draws_that_many() {
    for (zone, amount) in [
        (Zone::Battlefield, 3),
        (Zone::Graveyard, 3),
        (Zone::Battlefield, 0),
    ] {
        let (mut g, swan) = game();
        let mine = g.give(g.me, OGRE.name, zone);
        let theirs = g.give(g.them, OGRE.name, zone);
        for (source, drawn) in [(mine, [amount, 0]), (theirs, [0, amount])] {
            let before = libraries(&g);
            assert_eq!(deal(&mut g, source, swan, amount as u8), 0);
            assert_eq!(drew(&g, before), drawn, "{zone:?}");
            assert_eq!(g.s.object(swan).damage(), 0);
        }
    }
}

/// Wither changes what damage does, and none is dealt.
#[test]
fn a_source_with_wither_puts_no_counters() {
    let (mut g, swan) = game();
    let source = g.give(g.me, WITHERER.name, Zone::Battlefield);
    let before = libraries(&g);
    deal(&mut g, source, swan, 2);
    assert_eq!(drew(&g, before), [2, 0]);
    assert_eq!(g.s.counters_of(swan, CounterKind::MinusOne), 0);
}

/// Nothing was prevented "this way", so nobody draws.
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_draws_nothing() {
    let (mut g, swan) = game();
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let source = g.give(g.me, OGRE.name, Zone::Battlefield);
    let before = libraries(&g);
    assert_eq!(deal(&mut g, source, swan, 2), 2);
    assert_eq!(drew(&g, before), [0, 0]);
    assert_eq!(g.s.object(swan).damage(), 2);
}

/// One creature of the starting player's and three of the other player's, among them two Swans,
/// each deal 1 damage to each creature at one time. Each Swan has the starting player draw 1, for
/// the Ogre's damage, and its controller 3.
#[test]
fn each_controller_draws_for_their_own_sources() {
    let (mut g, _) = game();
    g.give(g.them, SWAN.name, Zone::Battlefield);
    g.give(g.them, OGRE.name, Zone::Battlefield);
    g.give(g.me, OGRE.name, Zone::Battlefield);
    assert_eq!(resolve(&mut g, BRAWL.name), [2, 6]);
}

/// One spell deals damage to both Swans at once, and its controller draws for each.
#[test]
fn two_of_them_dealt_damage_at_once_each_have_cards_drawn() {
    let (mut g, _) = game();
    g.give(g.me, SWAN.name, Zone::Battlefield);
    assert_eq!(resolve(&mut g, SWEEP.name), [4, 0]);
}

/// The Swan's controller chooses which applies first (see CR 616.1): doubled first, six damage is
/// prevented, and prevented first, three is.
#[test]
fn the_amount_is_what_this_effect_prevented() {
    for (other, first, drawn) in [
        (FURNACE.name, true, 6),
        (FURNACE.name, false, 3),
        (WARD.name, true, 2),
        (WARD.name, false, 3),
    ] {
        let (mut g, swan) = game();
        let other = g.give(g.them, other, Zone::Battlefield);
        let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
        let first = Some(if first { other } else { swan });
        let drew = blocked_by_the_swan(&mut g, swan, ogre, first);
        assert_eq!(drew, [drawn, 0]);
        assert_eq!(g.s.object(swan).zone(), Zone::Battlefield);
    }
}

/// The player who controlled a creature as it left draws for the damage it deals afterward, and not
/// its owner (see CR 608.2h).
#[test]
fn the_last_controller_of_a_source_that_left_draws() {
    let (mut g, _) = game();
    let stinger = g.give(g.them, STINGER.name, Zone::Battlefield);
    g.s.board().set_controller(stinger, g.me);
    g.current();
    let before = libraries(&g);
    let permanent = g.s.permanent_at(stinger).unwrap();
    let _ = g.s.mark_damage(permanent.into(), permanent, 1, false);
    g.decide();
    assert_eq!(g.s.object(stinger).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(drew(&g, before), [1, 0]);
}

/// A player who draws from an empty library loses at the next check (see CR 704.5b).
#[test]
fn drawing_from_an_empty_library_loses_the_game() {
    let (mut g, swan) = game();
    let source = g.give(g.me, OGRE.name, Zone::Battlefield);
    for card in g.s.library(g.me).to_vec() {
        (g.s)
            .move_object(&mut Sink::off(), card, Zone::Exile, Place::Top)
            .unwrap();
    }
    deal(&mut g, source, swan, 1);
    let step = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(matches!(step, Step::Over(_)));
}

/// Casts the sorcery `name` of the starting player's and answers any `ChooseObject` replacement
/// choice with `choice`, returning who drew how many cards and whether the player was asked.
fn resolve_choosing(g: &mut Game, name: &str, choice: Opt) -> ([usize; 2], bool) {
    let spell = g.give(g.me, name, Zone::Hand);
    let before = libraries(g);
    let mut asked = false;
    g.pick(cast(spell));
    while !(g.s.stack().is_empty() && g.s.triggers().is_empty()) {
        let d = g.decide();
        if d.kind == DecisionKind::ChooseObject {
            asked = true;
            g.pick(choice);
        } else {
            g.choose(Choice(0));
        }
    }
    (drew(g, before), asked)
}

/// When the Swan also has a shield counter, its controller chooses between the Swan's ability
/// (`Opt::Object(swan)`) and the shield counter (`Opt::Done`) (see CR 616.1). Choosing the
/// ability draws the cards and keeps the counter; choosing the counter removes it and draws
/// nothing.
#[test]
fn shield_counter_and_ability_on_the_same_permanent_ask_which_applies() {
    for (use_ability, expected_drawn, expected_counters) in [(true, 2, 1), (false, 0, 0)] {
        let (mut g, swan) = game();
        g.s.board()
            .set_counters(swan, CounterKind::Shield, 1)
            .unwrap();
        let choice = if use_ability {
            Opt::Object(swan)
        } else {
            Opt::Done
        };
        let (drawn, asked) = resolve_choosing(&mut g, SWEEP.name, choice);
        assert!(asked, "player should be asked to choose");
        assert_eq!(drawn, [expected_drawn, 0]);
        assert_eq!(
            g.s.counters_of(swan, CounterKind::Shield),
            expected_counters
        );
    }
}
