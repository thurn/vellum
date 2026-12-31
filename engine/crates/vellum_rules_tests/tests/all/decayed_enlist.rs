//! Decayed (see CR 702.147) and enlist (see CR 702.154): a decayed creature can't block,
//! sacrifices itself at end of combat when declared as an attacker (even if it loses decayed
//! before then), and is not sacrificed when created attacking; enlist offers eligible untapped
//! nonattacking creatures without summoning sickness (or with haste), reads the tapped
//! creature's power on resolution, and taps nothing when declined.

use std::sync::LazyLock;

use vellum_card::effect::build::{create_attacking_tokens, each_opponent, modify, target};
use vellum_card::{
    Ability, CardDef, Duration, Effect, Face, Governed, Keywords, ManaColor, ManaCost, ManaSet,
    Modification, Players, Purpose, RuleChange, TargetSpec, Trigger, Types, When,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// A 2/2 creature with decayed.
static DECAYED: CardDef = CardDef {
    name: "Test Decayed",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::DECAYED,
        abilities: &Ability::DECAYED,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 2/2 vanilla creature.
static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 3/3 vanilla creature.
static HILL: CardDef = CardDef {
    name: "Test Hill",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 3/3 creature with haste.
static HASTY: CardDef = CardDef {
    name: "Test Hasty",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        keywords: Keywords::HASTE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An instant that removes all abilities from target creature until end of turn.
static STRIP_ABILITIES: CardDef = CardDef {
    name: "Test Strip",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An instant that gives target creature +4/+0 until end of turn.
static PUMP_FOUR: CardDef = CardDef {
    name: "Test Pump",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 0)],
                Duration::EndOfTurn,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An attack trigger that creates a decayed token tapped and attacking.
static SPAWN_ATTACKING_DECAYED: Effect =
    create_attacking_tokens(Players::You, &DECAYED, 1, each_opponent());

static SPAWNER: CardDef = CardDef {
    name: "Test Spawner",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::ATTACKS).effect(&SPAWN_ATTACKING_DECAYED)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&DECAYED],
};

/// A 2/2 creature with enlist.
static ENLISTER: CardDef = CardDef {
    name: "Test Enlister",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::enlist()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Creatures can't attack you unless their controller pays {2} for each creature they control
/// that's attacking you."
static TAX: CardDef = CardDef {
    name: "Test Tax",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCost(ManaCost::generic(2)),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 1/1 creature that taps for mana.
static ELF: CardDef = CardDef {
    name: "Test Elf",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const DEFS: &[&CardDef] = &[
    &TAX,
    &ELF,
    &LAND,
    &DECAYED,
    &BEAR,
    &HILL,
    &HASTY,
    &STRIP_ABILITIES,
    &PUMP_FOUR,
    &SPAWNER,
    &ENLISTER,
];

static CARDS: LazyLock<CardTable> = LazyLock::new(|| CardTable::new(DEFS));

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (2, DECAYED.name),
            (2, BEAR.name),
            (2, HILL.name),
            (1, HASTY.name),
            (1, STRIP_ABILITIES.name),
            (1, PUMP_FOUR.name),
            (1, SPAWNER.name),
            (1, ENLISTER.name),
            (1, TAX.name),
            (1, ELF.name),
        ],
        Profile::EXACT,
    )
}

fn declare(g: &mut Game, attackers: &[Slot]) {
    g.at(g.s.turn().active(), TurnStep::BeginningOfCombat);
    g.pass_both();
    for &attacker in attackers {
        g.pick(Opt::attack(attacker));
    }
    if g.current().kind == DecisionKind::Attacker {
        g.pick(Opt::Done);
    }
}

fn pass_to_postcombat(g: &mut Game) {
    for _ in 0..100 {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            return;
        }
        assert_eq!(
            d.kind,
            DecisionKind::Priority,
            "unexpected decision {d:?} while passing to postcombat main"
        );
        g.pick(Opt::Pass);
    }
    panic!("never reached postcombat main");
}

#[test]
fn decayed_creature_cannot_block() {
    let mut g = game();
    assert!(g.t.can(Capability::CombatRequirements));
    let attacker = g.give(Seat::P0, BEAR.name, Zone::Battlefield);
    let _decayed = g.give(Seat::P1, DECAYED.name, Zone::Battlefield);

    declare(&mut g, &[attacker]);
    // Defender has only the decayed creature, which can't block, so no blocker decision is
    // asked and combat damage deals 2 before the game reaches P1's next decision.
    let d = g.decide();
    assert_ne!(d.kind, DecisionKind::Blocker);
    assert_eq!(g.s.player(Seat::P1).life(), 18);
}

#[test]
fn decayed_creature_sacrifices_at_end_of_combat_even_after_losing_abilities() {
    let mut g = game();
    let decayed = g.give(Seat::P0, DECAYED.name, Zone::Battlefield);
    let strip = g.give(Seat::P0, STRIP_ABILITIES.name, Zone::Hand);

    declare(&mut g, &[decayed]);
    // Resolve decayed's attack trigger (schedules the delayed end-of-combat sacrifice).
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert!(g.s.stack().is_empty());

    // Cast Test Strip on the decayed attacker so it loses all abilities before end of combat.
    g.pick(cast(strip));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(decayed));
    }
    g.pass_both();
    assert!(!g.s.derived(decayed).keywords.contains(Keywords::DECAYED));

    // Advance through combat damage and end of combat: the delayed sacrifice still triggers
    // and sacrifices it.
    pass_to_postcombat(&mut g);
    assert_eq!(g.s.player(Seat::P1).life(), 18);
    assert!(g.s.graveyard(Seat::P0).contains(&decayed));
}

#[test]
fn decayed_token_created_attacking_is_not_sacrificed() {
    let mut g = game();
    let spawner = g.give(Seat::P0, SPAWNER.name, Zone::Battlefield);

    declare(&mut g, &[spawner]);
    // Resolve the attack trigger that creates a decayed token tapped and attacking, then
    // advance past end of combat.
    pass_to_postcombat(&mut g);
    assert_eq!(g.s.player(Seat::P1).life(), 17);
    let decayed_tokens =
        g.s.battlefield()
            .iter()
            .filter(|&&slot| g.s.derived(slot).keywords.contains(Keywords::DECAYED))
            .count();
    assert_eq!(decayed_tokens, 1);
}

#[test]
fn enlist_excludes_summoning_sick_and_attackers_and_allows_haste() {
    let mut g = game();
    assert!(g.t.can(Capability::AttackChoices));
    let enlister = g.give(Seat::P0, ENLISTER.name, Zone::Battlefield);
    let co_attacker = g.give(Seat::P0, BEAR.name, Zone::Battlefield);
    // Cast Hill and Hasty on this turn so both have summoning sickness (only Hasty has haste).
    let sick = g.give(Seat::P0, HILL.name, Zone::Hand);
    let hasty = g.give(Seat::P0, HASTY.name, Zone::Hand);
    g.at(Seat::P0, TurnStep::PrecombatMain);
    g.pick(cast(sick));
    g.pass_both();
    g.pick(cast(hasty));
    g.pass_both();

    declare(&mut g, &[enlister, co_attacker]);

    // Enlist prompt: only the summoning-sick creature with haste is eligible (plus Done).
    // Neither the summoning-sick creature without haste, nor the co-attacker, nor the
    // enlister itself is offered.
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject);
    assert_eq!(d.prompt.purpose, Purpose::Enlist);
    assert_eq!(d.about.sole(), Some(enlister));
    let has =
        |opt| (0..d.candidates.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(opt));
    assert!(has(Opt::Object(hasty)));
    assert!(!has(Opt::Object(sick)));
    assert!(!has(Opt::Object(co_attacker)));
    assert!(!has(Opt::Object(enlister)));
    assert!(has(Opt::Done));

    // Decline enlist: nothing is tapped and Enlister stays 2/2.
    g.pick(Opt::Done);
    assert!(!g.s.object(hasty).is_tapped());
    assert!(g.s.stack().is_empty());

    pass_to_postcombat(&mut g);
    assert_eq!(g.s.player(Seat::P1).life(), 16);
}

#[test]
fn enlist_reads_tapped_creatures_power_on_resolution() {
    let mut g = game();
    let enlister = g.give(Seat::P0, ENLISTER.name, Zone::Battlefield);
    let hill = g.give(Seat::P0, HILL.name, Zone::Battlefield);
    let pump = g.give(Seat::P0, PUMP_FOUR.name, Zone::Hand);

    declare(&mut g, &[enlister]);

    // Enlist Hill Giant (3/3): it taps and puts the reflexive trigger on the stack.
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Enlist);
    g.pick(Opt::Object(hill));
    assert!(g.s.object(hill).is_tapped());
    assert_eq!(g.s.stack().len(), 1);

    // Pump Hill Giant by +4/+0 in response so its power is 7 when enlist's trigger resolves.
    g.pick(cast(pump));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    g.choose(super::cast::object_index(&d, hill).unwrap());

    // Resolve Pump (+4/+0 on Hill Giant -> 7/3), then resolve Enlist (+7/+0 on Enlister -> 9/2).
    g.pass_both();
    g.pass_both();
    let _ = g.decide();
    assert_eq!(g.s.player(Seat::P1).life(), 11);
}

/// Enlist is chosen before the cost to attack is paid (see CR 508.1g), so a creature whose mana
/// that cost still needs is not offered.
#[test]
fn enlist_does_not_offer_a_creature_whose_mana_the_cost_to_attack_needs() {
    for (lands, elf_offered) in [(1, false), (2, true)] {
        let mut g = game();
        g.give(Seat::P1, TAX.name, Zone::Battlefield);
        let enlister = g.give(Seat::P0, ENLISTER.name, Zone::Battlefield);
        let elf = g.give(Seat::P0, ELF.name, Zone::Battlefield);
        let bear = g.give(Seat::P0, BEAR.name, Zone::Battlefield);
        for _ in 0..lands {
            g.give(Seat::P0, LAND.name, Zone::Battlefield);
        }

        declare(&mut g, &[enlister]);

        let d = g.decide();
        let options: Vec<Opt> = (0..d.len() as u16)
            .map(|i| d.candidates.option(Choice(i)).expect("an option"))
            .collect();
        assert!(options.contains(&Opt::Object(bear)), "{options:?}");
        assert_eq!(
            options.contains(&Opt::Object(elf)),
            elf_offered,
            "{lands} lands"
        );
    }
}
