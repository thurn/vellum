//! "If damage would be dealt to this creature, sacrifice that many permanents instead."
//! ([`Rewrite::InsteadSacrificePermanents`], [CR 614.6]): "If an event is replaced, it never
//! happens."
//!
//! [`Rewrite::InsteadSacrificePermanents`]: vellum_card::Rewrite::InsteadSacrificePermanents
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146

use vellum_card::effect::build::{draw, permanents, you};
use vellum_card::prelude::{
    Filter, Governed, Keywords, ManaCost, Purpose, Recipients, RuleChange, When, card,
};
use vellum_card::trigger::{Dealing, DealtTo};
use vellum_card::{Amount, Effect, Replacement, Subject, Trigger};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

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

static LICH: CardDef = card(
    "Test Lich",
    &[creature(
        3,
        3,
        &[Ability::replacing(&Replacement::damage_to_this_sacrifices())],
    )],
);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3, &[])]);
static LINKER: CardDef = card(
    "Test Linker",
    &[Face {
        keywords: Keywords::LIFELINK,
        ..creature(2, 2, &[])
    }],
);
/// "Whenever this creature deals combat damage to a player, draw a card."
static BITER: CardDef = card(
    "Test Biter",
    &[creature(
        1,
        1,
        &[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1))],
    )],
);
/// "Whenever a creature deals combat damage to a player, draw a card."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[enchantment(&[Ability::triggered(
        &const { Trigger::deals_damage(Subject::A(CREATURE), Dealing::Combat, DealtTo::Player) },
    )
    .effect(&draw(you(), 1))])],
);
/// "This deals 2 damage to each creature."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(CREATURE)),
            amount: Amount::Fixed(2),
        })],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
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
    &LICH,
    &OGRE,
    &LINKER,
    &BITER,
    &WATCHER,
    &SWEEP,
    &UNPREVENTABLE,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, LICH.name),
    (2, OGRE.name),
    (1, LINKER.name),
    (1, BITER.name),
    (1, WATCHER.name),
    (1, SWEEP.name),
    (1, UNPREVENTABLE.name),
];

/// A game in which one player, the starting one if `mine`, controls a Test Lich and `lands` lands:
/// the player, the Lich and the lands. Interchangeable permanents are offered as the first of them
/// to have entered, so the lands are in the order they can be picked in.
fn game(lands: usize, mine: bool) -> (Game, Seat, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let player = if mine { g.me } else { g.them };
    let lich = g.give(player, LICH.name, Zone::Battlefield);
    let lands = give_lands(&mut g, player, lands);
    (g, player, lich, lands)
}

fn give_lands(g: &mut Game, player: Seat, lands: usize) -> Vec<Slot> {
    (0..lands)
        .map(|_| g.give(player, LAND.name, Zone::Battlefield))
        .collect()
}

fn controlled(g: &Game, player: Seat) -> usize {
    let s = &g.s;
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == player)
        .count()
}

/// Casts the Sweep and passes until it has resolved. `picks` are the permanents sacrificed, in the
/// order they are asked for. Returns how many each question said were left.
fn sweep(g: &mut Game, picks: &[Slot]) -> Vec<u16> {
    let spell = g.give(g.me, SWEEP.name, Zone::Hand);
    g.pick(cast(spell));
    let (mut picks, mut asked) = (picks.iter(), Vec::new());
    while !g.s.stack().is_empty() {
        let d = g.decide();
        if d.prompt.purpose == Purpose::Sacrifice {
            asked.push(d.prompt.most);
            g.pick_object(*picks.next().expect("no more questions"));
        } else {
            g.choose(Choice(0));
        }
    }
    asked
}

/// The starting player attacks with `attackers`, and `blocker` blocks the first. `picks` are the
/// permanents sacrificed. Returns how many cards the starting player drew.
fn attack(g: &mut Game, attackers: &[Slot], blocker: Slot, picks: &[Slot]) -> usize {
    g.at(g.me, TurnStep::BeginningOfCombat);
    let before = g.s.library(g.me).len();
    let target = attackers[0];
    let (mut attackers, mut picks) = (attackers.iter(), picks.iter());
    let mut chosen = false;
    loop {
        let d = g.decide();
        if g.s.turn().step() > TurnStep::CombatDamage {
            assert_eq!(picks.next(), None, "every pick was asked for");
            return before - g.s.library(g.me).len();
        }
        match d.kind {
            DecisionKind::Attacker => match attackers.next() {
                Some(&attacker) => g.pick(Opt::attack(attacker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker if !chosen => {
                chosen = true;
                g.pick(Opt::Block(blocker));
            }
            DecisionKind::Blocker => g.pick(Opt::Done),
            DecisionKind::BlockTarget => g.pick_object(target),
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Sacrifice => {
                g.pick_object(*picks.next().expect("no more questions"));
            }
            _ => g.choose(Choice(0)),
        }
    }
}

/// Its controller chooses two permanents, itself among them if they like, and no damage is dealt.
#[test]
fn the_controller_sacrifices_that_many_permanents_of_their_choice() {
    for sacrifices_itself in [false, true] {
        let (mut g, player, lich, lands) = game(3, false);
        let ogre = g.give(player, OGRE.name, Zone::Battlefield);
        let picks = [lands[0], if sacrifices_itself { lich } else { ogre }];
        assert_eq!(sweep(&mut g, &picks), [2, 1]);
        assert_eq!(controlled(&g, player), 3);
        let kept = if sacrifices_itself { ogre } else { lich };
        assert_eq!(g.s.object(kept).zone(), Zone::Battlefield);
        let marked = if sacrifices_itself { 2 } else { 0 };
        assert_eq!(g.s.object(kept).damage(), marked);
    }
}

#[test]
fn with_no_more_permanents_than_that_all_are_sacrificed_and_nothing_is_asked() {
    for lands in [0, 1] {
        let (mut g, player, _, _) = game(lands, false);
        assert!(sweep(&mut g, &[]).is_empty());
        assert_eq!(controlled(&g, player), 0);
    }
}

/// It is no prevention effect.
#[test]
fn damage_that_cant_be_prevented_is_replaced_too() {
    let (mut g, _, lich, lands) = game(3, false);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    assert_eq!(sweep(&mut g, &lands[..2]), [2, 1]);
    assert_eq!(g.s.object(lich).damage(), 0);
}

/// Each Lich replaces its own damage.
#[test]
fn two_of_them_dealt_damage_at_once_each_have_that_many_sacrificed() {
    let (mut g, player, _, lands) = game(3, false);
    g.give(player, LICH.name, Zone::Battlefield);
    // The second finds three permanents left and has two of them sacrificed. The last question is
    // between two identical Liches, so it is not asked.
    let asked = sweep(&mut g, &lands);
    assert_eq!(asked, [2, 1, 2]);
    assert_eq!(controlled(&g, player), 1);
}

/// The active player chooses first (see CR 101.4), whichever Lich came first.
#[test]
fn players_choose_in_turn_order() {
    let (mut g, them, _, theirs) = game(3, false);
    let me = g.me;
    g.give(me, LICH.name, Zone::Battlefield);
    let mine = give_lands(&mut g, me, 3);
    // Only permanents of the player asked are offered, so another order fails.
    let asked = sweep(&mut g, &[mine[0], mine[1], theirs[0], theirs[1]]);
    assert_eq!(asked, [2, 1, 2, 1]);
    assert_eq!((controlled(&g, me), controlled(&g, them)), (2, 2));
}

/// No damage was dealt to it, so the blocker's lifelink gains nothing.
#[test]
fn a_source_with_lifelink_gains_no_life() {
    let (mut g, _, lich, lands) = game(3, true);
    let linker = g.give(g.them, LINKER.name, Zone::Battlefield);
    let life = g.s.player(g.them).life();
    attack(&mut g, &[lich], linker, &lands[..2]);
    assert_eq!(g.s.player(g.them).life(), life);
    assert_eq!(g.s.object(lich).zone(), Zone::Battlefield);
}

/// The permanents are sacrificed as the other damage of the step is dealt, so an ability of one of
/// them that would trigger on that damage does not, and that of another permanent does.
#[test]
fn only_permanents_that_stay_trigger_on_damage_of_the_same_time() {
    for (watched, biter_goes, drawn) in [
        (false, false, 1),
        (false, true, 0),
        (true, true, 1),
        (true, false, 2),
    ] {
        let (mut g, player, lich, lands) = game(3, true);
        let biter = g.give(player, BITER.name, Zone::Battlefield);
        if watched {
            g.give(player, WATCHER.name, Zone::Battlefield);
        }
        let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
        let last = if biter_goes { biter } else { lands[2] };
        let drew = attack(&mut g, &[lich, biter], ogre, &[lands[0], lands[1], last]);
        assert_eq!(drew, drawn, "watched {watched}, biter goes {biter_goes}");
    }
}
