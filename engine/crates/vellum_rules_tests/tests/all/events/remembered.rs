//! What a permanent remembers of its turn: that it fought, and that it was dealt excess damage. Each
//! is read from the abilities that the game then offers its controller.

use vellum_card::effect::build::{fight, gain_life, nth_target, target, this, you};
use vellum_card::{Condition, Keywords, Objects};

use crate::LAND;
use crate::cast::{Game, cast, object_index};
use crate::facade::card::{Ability, CardDef, Cost, Face, Players, TargetKind, TargetSpec, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static STATUE: CardDef = card("Remembering Statue", &[creature(0, 3)]);
static BEAR: CardDef = card("Remembering Bear", &[creature(2, 2)]);
static GIANT: CardDef = card("Remembering Giant", &[creature(3, 5)]);

/// "Indestructible. {T}: You gain 1 life. Activate only if this creature was dealt excess damage
/// this turn."
static MARTYR: CardDef = card(
    "Remembering Martyr",
    &[Face {
        keywords: Keywords::INDESTRUCTIBLE.union(Keywords::HASTE),
        abilities: &[Ability::activated(Cost::TAP)
            .only_if(&Condition::ReceivedExcessThisTurn(this()))
            .effect(&gain_life(you(), 1))],
        ..creature(0, 2)
    }],
);

/// "{T}: You gain 1 life. Activate only if you control a creature that fought this turn."
static RING: CardDef = card(
    "Remembering Ring",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::TAP)
            .only_if(&Condition::FoughtThisTurn(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[CREATURE, Filter::Whose(&Players::You)]),
            }))
            .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target creature fights another target creature."
static DUEL: CardDef = card(
    "Remembering Duel",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, CREATURE),
                TargetSpec::one(TargetKind::Permanent, CREATURE),
            ])
            .effect(&fight(target(), nth_target(1)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &STATUE, &BEAR, &GIANT, &MARTYR, &RING, &DUEL]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (2, STATUE.name),
            (2, BEAR.name),
            (2, GIANT.name),
            (2, MARTYR.name),
            (2, RING.name),
            (4, DUEL.name),
        ],
        Profile::EXACT,
    )
}

/// Has the two creatures fight, by a sorcery of the starting player's.
fn duel(g: &mut Game, a: Slot, b: Slot) {
    let me = g.me;
    let spell = g.give(me, DUEL.name, Zone::Hand);
    g.pick(cast(spell));
    for creature in [a, b] {
        let d = g.current();
        g.choose(object_index(&d, creature).expect("the creature is a target"));
    }
    g.pass_both();
}

/// Whether the open priority decision offers an ability of the permanent in `slot`.
fn offers_ability(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len()).any(|i| {
        let option = d.candidates.option(Choice(u16::try_from(i).unwrap()));
        matches!(option, Some(Opt::Activate { slot: s, .. }) if s == slot)
    })
}

/// Two creatures with power 0 deal no damage and fought all the same, even though the card that asks
/// was not on the battlefield then.
#[test]
fn a_fight_is_remembered_by_a_card_that_came_later() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, STATUE.name, Zone::Battlefield);
    let theirs = g.give(them, STATUE.name, Zone::Battlefield);
    let watched = g.give(them, RING.name, Zone::Battlefield);
    duel(&mut g, mine, theirs);
    let ring = g.give(me, RING.name, Zone::Battlefield);
    assert!(offers_ability(&mut g, ring));
    assert!(!offers_ability(&mut g, watched), "only its controller's");
}

/// Two creatures of the opponent's that fought each other are none that the player controls.
#[test]
fn a_fight_between_an_opponents_creatures_is_not_the_players() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let ring = g.give(me, RING.name, Zone::Battlefield);
    g.give(me, STATUE.name, Zone::Battlefield);
    let a = g.give(them, STATUE.name, Zone::Battlefield);
    let b = g.give(them, GIANT.name, Zone::Battlefield);
    duel(&mut g, a, b);
    assert!(!offers_ability(&mut g, ring));
}

/// 2 damage is lethal to a creature with toughness 2 and no more, and 3 damage is 1 more. Once
/// the first 2 are marked on it, any further damage is all excess.
#[test]
fn excess_damage_is_remembered_by_the_creature_that_was_dealt_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(me, MARTYR.name, Zone::Battlefield);
    let other = g.give(me, MARTYR.name, Zone::Battlefield);
    let bears = [BEAR.name, BEAR.name].map(|name| g.give(them, name, Zone::Battlefield));
    let giant = g.give(them, GIANT.name, Zone::Battlefield);
    duel(&mut g, first, bears[0]);
    assert!(!offers_ability(&mut g, first), "exactly lethal");
    duel(&mut g, other, giant);
    assert!(offers_ability(&mut g, other));
    assert!(!offers_ability(&mut g, first), "another creature's damage");
    duel(&mut g, first, bears[1]);
    assert!(offers_ability(&mut g, first));
}
