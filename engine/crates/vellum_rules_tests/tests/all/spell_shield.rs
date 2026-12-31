//! "[This creature] can't be the target of black or red spells your opponents control."
//! ([`Governed::CantBeTargetedByOpponentsSpells`]): the ban as targets are chosen (CR 115.1a),
//! changed (CR 115.7a), chosen for a copy (CR 707.10c) and checked again as the spell resolves
//! (CR 608.2b). It is about spells of those colors alone that an opponent of the creature's
//! controller controls.

use vellum_card::effect::build::{copy_spell, destroy, modify, target};
use vellum_card::{
    Ability, CardDef, Colors, Cost, Duration, Effect, Face, Filter, Governed, Modification,
    ObjectAbility, Objects, Players, RuleChange, StackEffect, TargetChange, TargetKind, TargetSpec,
    Types, When,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

mod auras;

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(5),
    has_mana_cost: true,
    ..Face::EMPTY
};

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

static SHIELD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByOpponentsSpells {
        objects: Objects::This,
        spells: Filter::Colors(Colors::BLACK.union(Colors::RED)),
    },
    when: When::Never,
};

static SHIELDED: CardDef = card(
    "Test Spell Shield",
    &Face {
        abilities: &[Ability::rule_change(&SHIELD)],
        ..CREATURE
    },
);

static PLAIN: CardDef = card("Test Unshielded", &CREATURE);

/// A red artifact: "{0}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Red Tapper",
    &Face {
        types: Types::ARTIFACT,
        colors: Colors::RED,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&ANY_CREATURE)
            .effect(&Effect::Tap(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Destroy target creature."
const KILL: Face = Face {
    types: Types::INSTANT,
    abilities: &[Ability::spell()
        .target(&ANY_CREATURE)
        .effect(&destroy(target()))],
    has_mana_cost: true,
    ..Face::EMPTY
};

static RED: CardDef = card(
    "Test Red Kill",
    &Face {
        colors: Colors::RED,
        ..KILL
    },
);

static GOLD: CardDef = card(
    "Test Black and Green Kill",
    &Face {
        colors: Colors::BLACK.union(Colors::GREEN),
        ..KILL
    },
);

static GREEN: CardDef = card(
    "Test Green Kill",
    &Face {
        colors: Colors::GREEN,
        ..KILL
    },
);

/// "Gain control of target creature."
static SNATCH: CardDef = card(
    "Test Colorless Snatch",
    &Face {
        abilities: &[Ability::spell().target(&ANY_CREATURE).effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))],
        ..KILL
    },
);

/// "Change the target of target spell or ability with a single target."
static REDIRECT: CardDef = card(
    "Test Colorless Redirect",
    &Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell_or_ability().with_a_single_target())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }))],
        ..KILL
    },
);

/// "Copy target spell. You may choose new targets for the copy."
static COPY: CardDef = card(
    "Test Colorless Copy",
    &Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&copy_spell(target()))],
        ..KILL
    },
);

static TARGET_BAN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByOpponents(target()),
    when: When::Never,
};

/// "Target creature can't be the target of spells or abilities your opponents control this turn."
static LASTING_BAN: CardDef = card(
    "Test Lasting Ban",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().target(&ANY_CREATURE).effect(
            &vellum_card::effect::build::change_rule(&TARGET_BAN, Duration::EndOfTurn),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static GROUP_BAN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByOpponents(vellum_card::effect::build::permanents(
        vellum_card::phrases::creature_you_control(),
    )),
    when: When::Never,
};

/// "Creatures you control can't be the targets of spells or abilities your opponents control this
/// turn."
static LASTING_GROUP_BAN: CardDef = card(
    "Test Lasting Group Ban",
    &Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&vellum_card::effect::build::change_rule(
                &GROUP_BAN,
                Duration::EndOfTurn,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LASTING_GROUP_BAN,
    &LAND,
    &SHIELDED,
    &PLAIN,
    &TAPPER,
    &RED,
    &GOLD,
    &GREEN,
    &SNATCH,
    &REDIRECT,
    &COPY,
    &LASTING_BAN,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (2, SHIELDED.name),
            (2, PLAIN.name),
            (1, TAPPER.name),
            (1, RED.name),
            (1, GOLD.name),
            (1, GREEN.name),
            (1, SNATCH.name),
            (1, REDIRECT.name),
            (1, COPY.name),
            (2, LASTING_BAN.name),
            (1, LASTING_GROUP_BAN.name),
        ],
        Profile::EXACT,
    )
}

fn creature(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    g.give(player, def.name, Zone::Battlefield)
}

const TAP: ObjectAbility = ObjectAbility::own(0);

/// Whether the open priority decision offers `spell`.
fn offers(g: &mut Game, spell: Slot) -> bool {
    let d = g.current();
    index_of(&d, cast(spell)).is_some()
}

fn activate(g: &mut Game, tapper: Slot) {
    g.pick(Opt::Activate {
        slot: tapper,
        ability: TAP,
    });
}

/// Answers a choice of target with `slot`. A sole legal target is chosen without a question.
fn aim(g: &mut Game, slot: Slot) {
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        let at = object_index(&d, slot).unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
        g.choose(at);
    }
}

fn cast_at(g: &mut Game, spell: Slot, at: Slot) {
    g.pick(cast(spell));
    aim(g, at);
}

fn pass(g: &mut Game) {
    let d = g.current();
    g.choose(index_of(&d, Opt::Pass).expect("priority"));
}

/// The objects the stack entry at `place`, counted from the bottom, targets.
fn targets(g: &Game, place: usize) -> Vec<Option<Slot>> {
    let entry = &g.s.stack()[place];
    let slots = entry.targets.as_slice().iter();
    slots.map(|t| t.as_object().map(|r| r.slot)).collect()
}

#[test]
fn only_an_opponents_spell_of_those_colors_has_no_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let red = g.give(me, RED.name, Zone::Hand);
    let gold = g.give(me, GOLD.name, Zone::Hand);
    let green = g.give(me, GREEN.name, Zone::Hand);
    assert!(!offers(&mut g, red), "it is the only creature");
    assert!(!offers(&mut g, gold), "a black and green spell is black");
    cast_at(&mut g, green, shielded);
    g.pass_both();
    assert_eq!(g.s.object(shielded).zone(), Zone::Graveyard);
}

#[test]
fn an_ability_of_an_opponents_red_permanent_can_target_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    activate(&mut g, tapper);
    aim(&mut g, shielded);
    g.pass_both();
    assert!(g.s.object(shielded).is_tapped());
}

/// Each copy speaks of itself alone, and for its own controller's opponents.
#[test]
fn of_two_copies_only_the_opponents_is_out_of_reach() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = creature(&mut g, me, &SHIELDED);
    let theirs = creature(&mut g, them, &SHIELDED);
    let plain = creature(&mut g, them, &PLAIN);
    let red = g.give(me, RED.name, Zone::Hand);
    g.pick(cast(red));
    let d = g.current();
    assert!(object_index(&d, mine).is_some());
    assert!(object_index(&d, plain).is_some());
    assert!(object_index(&d, theirs).is_none());
}

/// The spell was aimed at a creature of its own controller, which an opponent then took.
#[test]
fn a_spell_does_nothing_once_an_opponent_controls_its_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, me, &SHIELDED);
    let red = g.give(me, RED.name, Zone::Hand);
    let snatch = g.give(them, SNATCH.name, Zone::Hand);
    cast_at(&mut g, red, shielded);
    pass(&mut g);
    cast_at(&mut g, snatch, shielded);
    g.pass_both();
    assert_eq!(g.s.controller(shielded), them);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(shielded).zone(), Zone::Battlefield);
}

/// The creature's controller takes over the choice of target, but not the spell.
#[test]
fn an_opponents_red_spell_cannot_be_redirected_to_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &PLAIN);
    let shielded = creature(&mut g, them, &SHIELDED);
    let second = creature(&mut g, me, &PLAIN);
    let red = g.give(me, RED.name, Zone::Hand);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, red, first);
    pass(&mut g);
    g.pick(cast(redirect));
    g.pass_both();
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        assert!(object_index(&d, shielded).is_none(), "{d:?}");
        aim(&mut g, second);
    }
    assert_eq!(targets(&g, 0), [Some(second)]);
}

/// Whether the copy of `spell`, cast at another creature, may be aimed at a shielded one.
fn copy_may_target(spell: &CardDef) -> bool {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &PLAIN);
    creature(&mut g, them, &PLAIN);
    let shielded = creature(&mut g, them, &SHIELDED);
    let spell = g.give(me, spell.name, Zone::Hand);
    let copy = g.give(me, COPY.name, Zone::Hand);
    cast_at(&mut g, spell, first);
    g.pick(cast(copy));
    g.pass_both();
    let d = g.current();
    assert_ne!(d.kind, DecisionKind::Priority, "{d:?}");
    index_of(&d, Opt::Object(shielded)).is_some()
}

/// A copy has the colors of the spell it copies before it is on the stack.
#[test]
fn a_copy_of_an_opponents_red_spell_cannot_choose_it() {
    assert!(!copy_may_target(&RED));
    assert!(copy_may_target(&GREEN));
}

/// Casting a lasting opponent-targeting ban on an opponent's creature prevents that opponent from
/// targeting their own creature (fizzling their spell on the stack) while still allowing the
/// caster to target it.
#[test]
fn lasting_opponent_ban_uses_spells_controller_not_creatures() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = creature(&mut g, them, &PLAIN);
    let their_kill = g.give(them, GREEN.name, Zone::Hand);
    let my_ban = g.give(me, LASTING_BAN.name, Zone::Hand);
    let my_kill = g.give(me, GREEN.name, Zone::Hand);
    // Opponent targets their own creature; I respond with the ban.
    pass(&mut g);
    cast_at(&mut g, their_kill, theirs);
    pass(&mut g);
    cast_at(&mut g, my_ban, theirs);
    g.pass_both();
    // Their spell on the stack now has an illegal target and fizzles.
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(theirs).zone(), Zone::Battlefield);
    // Opponent cannot cast a new spell targeting their own creature, nor tap it with an ability.
    let their_second = g.give(them, RED.name, Zone::Hand);
    let their_tapper = g.give(them, TAPPER.name, Zone::Battlefield);
    pass(&mut g);
    assert!(!offers(&mut g, their_second));
    assert!(
        index_of(
            &g.current(),
            Opt::Activate {
                slot: their_tapper,
                ability: TAP,
            }
        )
        .is_none()
    );
    // I can still target their creature with my own spell.
    pass(&mut g);
    cast_at(&mut g, my_kill, theirs);
    g.pass_both();
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
}

/// See CR 611.2c: the effect changes the rules of the game rather than the creatures, so it is about
/// a creature that arrives after it began too, and about none that its player doesn't control. It
/// stops abilities as well as spells.
#[test]
fn a_lasting_ban_on_a_group_covers_creatures_that_arrive_later() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let ban = g.give(me, LASTING_GROUP_BAN.name, Zone::Hand);
    g.pick(cast(ban));
    g.pass_both();
    let mine = creature(&mut g, me, &PLAIN);
    let their_kill = g.give(them, GREEN.name, Zone::Hand);
    let their_tapper = g.give(them, TAPPER.name, Zone::Battlefield);
    let my_kill = g.give(me, GREEN.name, Zone::Hand);
    assert!(
        offers(&mut g, my_kill),
        "its controller can still target it"
    );
    pass(&mut g);
    let tap = Opt::Activate {
        slot: their_tapper,
        ability: TAP,
    };
    assert!(!offers(&mut g, their_kill));
    assert!(index_of(&g.current(), tap).is_none());
    let theirs = creature(&mut g, them, &PLAIN);
    cast_at(&mut g, their_kill, theirs);
    let place = g.s.stack().len() - 1;
    assert_eq!(targets(&g, place), [Some(theirs)]);
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
}
