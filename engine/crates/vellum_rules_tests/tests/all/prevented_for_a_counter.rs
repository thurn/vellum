//! "If a source would deal damage to you, prevent that damage and put a charge counter on this
//! enchantment" ([CR 615.5]): "Some prevention effects also include an additional effect". Each
//! source puts one counter however much it would deal, sources that deal damage together put one
//! each, and damage that can't be prevented puts one too (see CR 615.12).
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::prelude::{Governed, RuleChange, When, card};
use vellum_card::{Replaced, Replacement, Rewrite};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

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

static HALO: CardDef = card(
    "Test Halo",
    &[enchantment(&[Ability::replacing(
        &Replacement::prevents_damage_for_a_counter(Players::You, CounterKind::Charge),
    )])],
);
/// "If a source would deal damage to this creature, prevent that damage and put a charge counter
/// on this creature."
static HULL: CardDef = card(
    "Test Hull",
    &[creature(
        1,
        1,
        &[Ability::replacing(&Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndPutCounter(CounterKind::Charge),
        })],
    )],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2, &[])]);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
/// "Prevent all damage that would be dealt to you."
static CHASM: CardDef = card(
    "Test Chasm",
    &[enchantment(&[Ability::replacing(
        &Replacement::prevents_damage_to(Players::You),
    )])],
);
/// "If a source would deal damage to a permanent or player, it deals double that damage instead."
static FURNACE: CardDef = card(
    "Test Furnace",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_damage(2),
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

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &HALO,
    &HULL,
    &BEAR,
    &OGRE,
    &CHASM,
    &FURNACE,
    &UNPREVENTABLE,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, HALO.name),
    (2, HULL.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (1, CHASM.name),
    (1, FURNACE.name),
    (1, UNPREVENTABLE.name),
];

/// The game after a Test Bear and a Test Ogre of the other player attack the starting player, who
/// controls `mine` and blocks nothing, with the slots of `mine` and how often an order of
/// replacements was asked for. Each such question takes its last answer.
fn attacked(mine: &[&str]) -> (Game, Vec<Slot>, usize) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slots: Vec<Slot> = (mine.iter())
        .map(|name| g.give(g.me, name, Zone::Battlefield))
        .collect();
    let mut attackers = [BEAR.name, OGRE.name]
        .map(|name| g.give(g.them, name, Zone::Battlefield))
        .into_iter();
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.them, TurnStep::BeginningOfCombat);
    let mut asked = 0;
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            return (g, slots, asked);
        }
        match d.kind {
            DecisionKind::Attacker => match attackers.next() {
                Some(attacker) => g.pick(Opt::attack(attacker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::ChooseObject => {
                asked += 1;
                g.choose(Choice::at(d.len() - 1));
            }
            DecisionKind::Blocker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

fn charges(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::Charge)
}

fn my_life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn each_source_puts_one_counter_however_much_it_would_deal() {
    let (g, mine, asked) = attacked(&[HALO.name]);
    assert_eq!(my_life(&g), 20);
    assert_eq!((charges(&g, mine[0]), asked), (2, 0));
}

/// No order of a doubling and the prevention changes what happens, so none is asked for.
#[test]
fn doubled_damage_still_puts_one_counter_for_each_source() {
    let (g, mine, asked) = attacked(&[HALO.name, FURNACE.name]);
    assert_eq!(my_life(&g), 20);
    assert_eq!((charges(&g, mine[0]), asked), (2, 0));
}

/// The first to prevent the damage leaves the other none, so the affected player chooses for each
/// source (see CR 616.1).
#[test]
fn two_of_them_share_the_sources_as_their_controller_chooses() {
    let (g, mine, asked) = attacked(&[HALO.name, HALO.name]);
    assert_eq!(my_life(&g), 20);
    assert_eq!(asked, 2);
    assert_eq!([charges(&g, mine[0]), charges(&g, mine[1])], [0, 2]);
}

#[test]
fn an_effect_that_prevents_all_the_damage_spares_the_counters() {
    let (g, mine, asked) = attacked(&[HALO.name, CHASM.name]);
    assert_eq!(my_life(&g), 20);
    assert_eq!((charges(&g, mine[0]), asked), (0, 0));
}

/// Both effects apply to damage that can't be prevented, in either order alike.
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_puts_a_counter_on_each() {
    let (g, mine, asked) = attacked(&[HALO.name, HALO.name, UNPREVENTABLE.name]);
    assert_eq!(my_life(&g), 15, "2 + 3");
    assert_eq!(asked, 0);
    assert_eq!([charges(&g, mine[0]), charges(&g, mine[1])], [2, 2]);
}

/// Outside combat, and only for the player and the permanent each names.
#[test]
fn it_is_for_damage_to_its_controller_or_to_itself_alone() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let halo = g.give(g.me, HALO.name, Zone::Battlefield);
    let hull = g.give(g.me, HULL.name, Zone::Battlefield);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(ogre);
    let recipients = [
        (Recipient::Player(g.me), 0, [1, 0]),
        (Recipient::Player(g.them), 3, [1, 0]),
        (Recipient::Permanent(g.s.object_ref(hull)), 0, [1, 1]),
        (Recipient::Permanent(g.s.object_ref(ogre)), 3, [1, 1]),
    ];
    for (to, dealt, counters) in recipients {
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        let done = crate::facade::combat::damage::deal(&mut game, source, to, 3, false);
        assert_eq!(done.unwrap(), dealt, "{to:?}");
        assert_eq!([charges(&g, halo), charges(&g, hull)], counters, "{to:?}");
    }
}
