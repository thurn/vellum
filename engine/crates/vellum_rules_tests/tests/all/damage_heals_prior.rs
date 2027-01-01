//! "If damage would be dealt to this creature, instead that damage is dealt, but all other damage
//! already dealt to it is healed." ([`Rewrite::DealAndClearPriorDamage`]), with test-only cards.
//!
//! [`Rewrite::DealAndClearPriorDamage`]: vellum_card::Rewrite::DealAndClearPriorDamage

use vellum_card::effect::build::{permanents, target};
use vellum_card::prelude::{
    Filter, Governed, Keywords, ManaCost, Recipients, RuleChange, When, card,
};
use vellum_card::{Amount, DamageInstruction, Effect, Objects, Replacement, TargetSpec, Trigger};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const YOUR_CREATURES: Objects = permanents(Filter::All(&[CREATURE, Filter::Whose(&Players::You)]));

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

static HEALER: CardDef = card(
    "Test Healer",
    &[creature(
        3,
        5,
        &[Ability::replacing(&Replacement::DAMAGE_HEALS_PRIOR)],
    )],
);
static OGRE: CardDef = card("Test Ogre", &[creature(2, 9, &[])]);
static GIANT: CardDef = card("Test Giant", &[creature(3, 9, &[])]);
static WITHERER: CardDef = card(
    "Test Witherer",
    &[Face {
        keywords: Keywords::WITHER,
        ..creature(1, 9, &[])
    }],
);
/// "This deals 2 damage to each creature."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[Face {
        types: Types::INSTANT,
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
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })],
        ..Face::EMPTY
    }],
);

/// "Creatures you control each deal damage equal to their power to target creature."
static BITE: CardDef = card(
    "Test Bite",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(CREATURE))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: YOUR_CREATURES,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(YOUR_CREATURES),
            }))],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);
/// "Whenever a creature is dealt excess damage, you gain that much life."
static TALLY: CardDef = card(
    "Test Tally",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[
            Ability::triggered(&Trigger::is_dealt_excess_damage(CREATURE)).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Carried,
                },
            ),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &HEALER,
    &OGRE,
    &GIANT,
    &WITHERER,
    &SWEEP,
    &UNPREVENTABLE,
    &BITE,
    &TALLY,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, HEALER.name),
    (2, OGRE.name),
    (2, GIANT.name),
    (2, WITHERER.name),
    (4, SWEEP.name),
    (1, UNPREVENTABLE.name),
    (1, BITE.name),
    (1, TALLY.name),
];

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let healer = g.give(g.me, HEALER.name, Zone::Battlefield);
    (g, healer)
}

fn sweep(g: &mut Game) {
    let spell = g.give(g.me, SWEEP.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

fn damage(g: &Game, slot: Slot) -> Option<i64> {
    let object = g.s.object(slot);
    (object.zone() == Zone::Battlefield).then(|| vellum_kernel::Number::to_i64(object.damage()))
}

/// The Healer attacks and all of `blockers` block it, until combat damage has been dealt.
fn attack_into(g: &mut Game, healer: Slot, blockers: &[Slot]) {
    g.give(g.me, SWEEP.name, Zone::Hand);
    g.at(g.me, TurnStep::BeginningOfCombat);
    let (mut attackers, mut blockers) = ([healer].into_iter(), blockers.iter());
    loop {
        let d = g.decide();
        // Its holder is asked at every priority, so the game waits once the damage is dealt.
        if g.s.turn().step() == TurnStep::CombatDamage && d.kind == DecisionKind::Priority {
            return;
        }
        match d.kind {
            DecisionKind::Attacker => match attackers.next() {
                Some(attacker) => g.pick(Opt::attack(attacker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => match blockers.next() {
                Some(&blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            _ => g.choose(Choice(0)),
        }
    }
}

/// Another creature dealt the same damage keeps all of it.
#[test]
fn each_damage_heals_what_was_dealt_before() {
    let (mut g, healer) = game();
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    for n in 1..=3 {
        sweep(&mut g);
        assert_eq!(damage(&g, healer), Some(2));
        assert_eq!(damage(&g, ogre), Some(2 * n));
    }
}

/// It is no prevention effect.
#[test]
fn damage_that_cant_be_prevented_heals_too() {
    let (mut g, healer) = game();
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    for _ in 0..3 {
        sweep(&mut g);
    }
    assert_eq!(damage(&g, healer), Some(2));
}

/// "All combat damage that's been assigned is dealt simultaneously" (see CR 510.2): what two
/// blockers deal adds up, and only the damage from before combat is healed.
#[test]
fn damage_dealt_at_the_same_time_is_not_healed() {
    let (mut g, healer) = game();
    let blockers = [OGRE.name; 2].map(|name| g.give(g.them, name, Zone::Battlefield));
    sweep(&mut g);
    attack_into(&mut g, healer, &blockers);
    assert_eq!(damage(&g, healer), Some(4));
}

#[test]
fn lethal_damage_dealt_at_the_same_time_destroys_it() {
    let (mut g, healer) = game();
    let blockers = [OGRE.name, GIANT.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    attack_into(&mut g, healer, &blockers);
    assert_eq!(damage(&g, healer), None);
}

/// What is lethal to it is all of its toughness, as the damage heals what was marked: the 4 that
/// two creatures deal it at once are no excess damage (see CR 120.10), in combat or not.
#[test]
fn healed_damage_makes_no_damage_excess() {
    for combat in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        g.give(me, TALLY.name, Zone::Battlefield);
        let (mine, theirs) = if combat { (me, them) } else { (them, me) };
        let healer = g.give(mine, HEALER.name, Zone::Battlefield);
        let ogres = [OGRE.name; 2].map(|name| g.give(theirs, name, Zone::Battlefield));
        let life = g.s.player(me).life();
        sweep(&mut g);
        if combat {
            attack_into(&mut g, healer, &ogres);
        } else {
            let bite = g.give(me, BITE.name, Zone::Hand);
            g.pick(cast(bite));
            g.pick_object(healer);
            g.give(me, SWEEP.name, Zone::Hand);
            g.pass_both();
        }
        assert_eq!(damage(&g, healer), Some(4), "in combat: {combat}");
        assert!(g.s.stack().is_empty());
        assert_eq!(g.s.player(me).life(), life);
    }
}

/// Damage from a source with wither is damage, though none of it is marked.
#[test]
fn damage_dealt_as_counters_heals_the_marked_damage() {
    let (mut g, healer) = game();
    let blocker = g.give(g.them, WITHERER.name, Zone::Battlefield);
    sweep(&mut g);
    attack_into(&mut g, healer, &[blocker]);
    assert_eq!(damage(&g, healer), Some(0));
    assert_eq!(g.s.derived(healer).toughness, 4);
}

/// Healing doesn't undo that a source with deathtouch dealt it damage (see CR 704.5h).
#[test]
fn healing_leaves_the_mark_of_deathtouch() {
    let (mut g, healer) = game();
    g.current();
    let permanent = g.s.permanent_at(healer).unwrap();
    let _ =
        g.s.mark_deathtouch_damage(permanent.into(), permanent, 1, false);
    g.s.heal_damage(permanent);
    assert_eq!(damage(&g, healer), Some(0));
    assert!(g.s.object(healer).took_deathtouch_damage());
}
