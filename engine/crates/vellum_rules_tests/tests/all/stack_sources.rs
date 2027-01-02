//! Damage dealt by each of several permanents when they are a stack of identical tokens: every
//! token is a source of its own.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{add_counters, damage_from, target};
use vellum_card::prelude::creature_you_control;
use vellum_card::{
    Ability, Amount, CardDef, CounterKind, Face, Filter, Governed, Keywords, ManaCost, Objects,
    PlayerRules, Players, Recipients, RuleChange, TargetSpec, Trigger, Types, When,
    Zone as CardZone,
};

use crate::facade::table::Capability;
use crate::facade::{CardTable, Decklist, Seat};

use super::LAND;
use super::stacks::{
    cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};

/// "Each creature you control deals damage equal to its power to target creature you don't
/// control."
const PACK: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: creature_you_control(),
};

static PACK_SPELL: CardDef = CardDef {
    name: "Test Pack Spell",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Not(&creature_you_control())))
            .effect(&damage_from(
                PACK,
                &Recipients::Permanents(target()),
                Amount::Power(PACK),
            ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BITER: CardDef = CardDef {
    name: "Test Lifelink Biter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: ManaCost::new(1, [0; 6]),
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::LIFELINK,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static WALL: CardDef = CardDef {
    name: "Test Great Wall",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(0),
        toughness: Some(100),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever you cast a spell, this creature deals damage equal to its power to each creature
/// you don't control."
static ZAPPER: CardDef = CardDef {
    name: "Test Zapper",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&damage_from(
                Objects::This,
                &Recipients::Permanents(Objects::All {
                    zone: CardZone::Battlefield,
                    filter: Filter::Not(&creature_you_control()),
                }),
                Amount::Power(Objects::This),
            )),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Each creature you control deals damage equal to its power to each opponent."
static PACK_OPPONENTS_SPELL: CardDef = CardDef {
    name: "Test Pack Opponents Spell",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&damage_from(
            PACK,
            &Recipients::Players(Players::EachOpponent),
            Amount::Power(PACK),
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Enables `Capability::GatherDamage` without altering the damage dealt in this test.
/// A 0/1 creature you control so it neither deals damage nor becomes a target of `PACK_SPELL`.
static GATHERER: CardDef = CardDef {
    name: "Test Gatherer",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::DAMAGE_AS_WITHER),
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever you gain life, put a +1/+1 counter on this creature."
static GAIN_WATCHER: CardDef = CardDef {
    name: "Test Gain Watcher",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(0),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
                Objects::This,
                CounterKind::PlusOne,
                1,
            )),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &PACK_SPELL, &BITER, &WALL, &ZAPPER]);

static GATHERED_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &PACK_SPELL,
    &PACK_OPPONENTS_SPELL,
    &BITER,
    &WALL,
    &GATHERER,
    &GAIN_WATCHER,
]);

const DECK: &Decklist = &[
    (50, "Test Land"),
    (2, "Test Zapper"),
    (4, "Test Pack Spell"),
    (2, "Test Lifelink Biter"),
    (2, "Test Great Wall"),
];

const GATHERED_DECK: &Decklist = &[
    (46, "Test Land"),
    (2, "Test Pack Spell"),
    (2, "Test Pack Opponents Spell"),
    (2, "Test Lifelink Biter"),
    (2, "Test Great Wall"),
    (2, "Test Gatherer"),
    (2, "Test Gain Watcher"),
];

#[test]
fn each_token_of_a_stack_deals_its_own_damage() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let other = *Seat::ALL.iter().find(|&&seat| seat != caster).unwrap();
    put_token_stack_on_battlefield(&t, &mut s, caster, &BITER, 7);
    let wall = put_token_stack_on_battlefield(&t, &mut s, other, &WALL, 1);
    let life = vellum_kernel::Number::to_i64(s.player(caster).life());
    cast_the_spell(&t, &mut s, "Test Pack Spell", wall);
    assert_eq!(vellum_kernel::Number::to_i64(s.object(wall).damage()), 14);
    // Lifelink of each of the seven tokens.
    assert_eq!(
        vellum_kernel::Number::to_i64(s.player(caster).life()),
        life + 14
    );
}

/// Each of seven tokens has its own trigger, and each trigger deals one token's damage. The spell
/// that triggers them has all seven deal their damage too.
#[test]
fn a_token_of_a_stack_that_deals_damage_itself_deals_it_once() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let other = *Seat::ALL.iter().find(|&&seat| seat != caster).unwrap();
    put_token_stack_on_battlefield(&t, &mut s, caster, &ZAPPER, 7);
    let wall = put_token_stack_on_battlefield(&t, &mut s, other, &WALL, 1);
    cast_the_spell(&t, &mut s, "Test Pack Spell", wall);
    assert_eq!(vellum_kernel::Number::to_i64(s.object(wall).damage()), 14);
}

/// With `Capability::GatherDamage` active, a stack of lifelink tokens dealing noncombat damage
/// to one creature or to opponents still causes one life-gain event per token (CR 702.15e).
#[test]
fn gathered_lifelink_stack_gains_life_once_per_token() {
    for (spell, to_creature) in [
        ("Test Pack Spell", true),
        ("Test Pack Opponents Spell", false),
    ] {
        let (t, mut s) = large_game_of(&GATHERED_CARDS, GATHERED_DECK);
        assert!(t.can(Capability::GatherDamage));
        let caster = refresh_and_decide(&t, &mut s).player;
        let other = *Seat::ALL.iter().find(|&&seat| seat != caster).unwrap();
        put_token_stack_on_battlefield(&t, &mut s, caster, &GATHERER, 1);
        let watcher = put_token_stack_on_battlefield(&t, &mut s, caster, &GAIN_WATCHER, 1);
        put_token_stack_on_battlefield(&t, &mut s, caster, &BITER, 3);
        let wall = put_token_stack_on_battlefield(&t, &mut s, other, &WALL, 1);
        let life = vellum_kernel::Number::to_i64(s.player(caster).life());
        let other_life = vellum_kernel::Number::to_i64(s.player(other).life());
        cast_the_spell(&t, &mut s, spell, wall);
        if to_creature {
            assert_eq!(s.counters(wall).get(CounterKind::MinusOne), 6, "{spell}");
        } else {
            assert_eq!(
                vellum_kernel::Number::to_i64(s.player(other).life()),
                other_life - 6,
                "{spell}"
            );
        }
        assert_eq!(
            vellum_kernel::Number::to_i64(s.player(caster).life()),
            life + 6,
            "{spell}"
        );
        assert_eq!(
            s.counters(watcher).get(CounterKind::PlusOne),
            3,
            "{spell}: expected one life-gain event per lifelink token"
        );
    }
}
