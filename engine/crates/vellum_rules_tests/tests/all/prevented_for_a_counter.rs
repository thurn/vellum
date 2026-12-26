//! "If a source would deal damage to you, prevent that damage and put a charge counter on this
//! enchantment" ([CR 615.5]): "Some prevention effects also include an additional effect". Each
//! source puts one counter however much it would deal, sources that deal damage together put one
//! each, and damage that can't be prevented puts one too (see CR 615.12). And "If a source would
//! deal damage to you, prevent 1 of that damage" (see CR 615.10), which is a prevention with no
//! additional effect that leaves the rest of each source's damage.
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::prelude::{
    DamageMatch, Filter, Governed, Objects, Recipients, RuleChange, When, card,
};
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
/// "If a creature would deal combat damage to this creature, prevent that damage and put a +1/+1
/// counter on this creature."
static HYDRA: CardDef = card(
    "Test Hydra",
    &[creature(
        5,
        5,
        &[Ability::replacing(
            &Replacement::prevents_damage_matching_for_a_counter(
                &DamageMatch {
                    source: Filter::Types(Types::CREATURE),
                    to: Some(Recipients::Permanents(Objects::This)),
                    combat: Some(true),
                },
                CounterKind::PlusOne,
            ),
        )],
    )],
);
/// "If a source would deal damage to you, prevent 1 of that damage."
static GUARD: CardDef = card(
    "Test Guard",
    &[enchantment(&[Ability::replacing(
        &Replacement::prevents_some_damage(
            &DamageMatch {
                to: Some(Recipients::Players(Players::You)),
                ..DamageMatch::ANY
            },
            1,
        ),
    )])],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2, &[])]);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
static GIANT: CardDef = card("Test Giant", &[creature(5, 5, &[])]);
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
    &HYDRA,
    &BEAR,
    &OGRE,
    &GIANT,
    &CHASM,
    &FURNACE,
    &UNPREVENTABLE,
    &GUARD,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, HALO.name),
    (2, HULL.name),
    (2, HYDRA.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (2, GIANT.name),
    (1, CHASM.name),
    (1, FURNACE.name),
    (1, UNPREVENTABLE.name),
    (2, GUARD.name),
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

/// The Test Bear's 2 and the Test Ogre's 3 are separate events, each 1 less.
#[test]
fn an_amount_is_prevented_of_each_sources_damage() {
    let (g, _, asked) = attacked(&[GUARD.name]);
    assert_eq!((my_life(&g), asked), (17, 0), "1 + 2");
}

/// Each applies once to each source's damage, in either order alike, so nothing is asked.
#[test]
fn two_that_prevent_an_amount_both_apply() {
    let (g, _, asked) = attacked(&[GUARD.name, GUARD.name]);
    assert_eq!((my_life(&g), asked), (19, 0), "0 + 1");
}

/// Doubling first and preventing after it leaves more, so the affected player chooses the order
/// for each source (see CR 616.1). The last answer doubles first.
#[test]
fn an_amount_prevented_and_a_doubling_are_ordered_by_the_affected_player() {
    let (g, _, asked) = attacked(&[GUARD.name, FURNACE.name]);
    assert_eq!((my_life(&g), asked), (12, 2), "2 * 2 - 1 + 3 * 2 - 1");
}

#[test]
fn an_amount_is_not_prevented_of_damage_that_cant_be_prevented() {
    let (g, _, asked) = attacked(&[GUARD.name, UNPREVENTABLE.name]);
    assert_eq!((my_life(&g), asked), (15, 0), "2 + 3");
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

/// Combat damage from a creature to Hydra is prevented and puts one +1/+1 counter per creature,
/// while noncombat damage is dealt normally without putting a counter.
#[test]
fn combat_damage_from_creature_puts_one_counter_and_noncombat_is_not_prevented() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();

    let to_hydra = Recipient::Permanent(g.s.object_ref(hydra));
    let ogre_ref = g.s.object_ref(ogre);
    let giant_ref = g.s.object_ref(giant);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert_eq!(
        crate::facade::combat::damage::deal(&mut game, ogre_ref, to_hydra, 3, false).unwrap(),
        3,
        "noncombat damage is not prevented"
    );
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 0);

    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert_eq!(
        crate::facade::combat::damage::deal(&mut game, ogre_ref, to_hydra, 3, true).unwrap(),
        0,
        "combat damage from a creature is prevented"
    );
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 1);

    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert_eq!(
        crate::facade::combat::damage::deal(&mut game, giant_ref, to_hydra, 5, true).unwrap(),
        0,
        "5 combat damage still puts only one counter"
    );
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 2);
}

/// Unpreventable lethal combat damage (5 to a 5/5) is dealt and puts a +1/+1 counter before
/// state-based actions check for lethal damage, so the Hydra survives as a 6/6 with 5 damage.
#[test]
fn unpreventable_lethal_combat_damage_puts_counter_before_sba() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let _unpreventable = g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    // Guarantee `g.them` gets priority in PostcombatMain (before Cleanup clears damage).
    let _land = g.give(g.them, LAND.name, Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.them, TurnStep::BeginningOfCombat);
    let mut attacked = false;
    let mut blocked = false;
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            break;
        }
        match d.kind {
            DecisionKind::Attacker => {
                if attacked {
                    g.pick(Opt::Done);
                } else {
                    attacked = true;
                    g.pick(Opt::attack(giant));
                }
            }
            DecisionKind::Blocker => {
                if blocked {
                    g.pick(Opt::Done);
                } else {
                    blocked = true;
                    g.pick(Opt::Block(hydra));
                }
            }
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(g.s.object(hydra).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 1);
    assert_eq!(g.s.object(hydra).damage(), 5);
}
