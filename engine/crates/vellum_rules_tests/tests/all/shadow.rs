use vellum_card::{
    Ability, CardDef, Face, Governed, Keywords, Objects, Players, RuleChange, Types, When,
    definition::Shape,
};
use vellum_kernel::format::Format;

use crate::facade::combat::can_block;
use crate::facade::ids::Seat;
use crate::facade::state::TurnStep;
use crate::facade::{CardTable, GameTable, Profile, Scratch, State};

use super::LAND;
use super::events::{BEAR, put};

const fn creature(name: &'static str) -> CardDef {
    // A test definition needs a static face so the table can retain it.
    CardDef {
        name,
        shape: Shape::Single,
        faces: &[],
        tokens: &[],
    }
}

const fn face(keywords: Keywords) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static SHADOW: CardDef = CardDef {
    faces: &[face(Keywords::SHADOW)],
    ..creature("Test Shadow")
};
static SHADOW_FLYER: CardDef = CardDef {
    faces: &[face(Keywords::SHADOW.union(Keywords::FLYING))],
    ..creature("Test Shadow Flyer")
};
static SHADOW_REACH: CardDef = CardDef {
    faces: &[face(Keywords::SHADOW.union(Keywords::REACH))],
    ..creature("Test Shadow Reach")
};
static FLYER: CardDef = CardDef {
    faces: &[face(Keywords::FLYING)],
    ..creature("Test Flyer")
};

static CARDS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &SHADOW, &SHADOW_FLYER, &SHADOW_REACH, &FLYER]);

#[test]
fn shadow_blocks_in_both_directions_and_combines_with_flying() {
    let deck = [
        (1, "Test Bear"),
        (1, "Test Shadow"),
        (1, "Test Shadow Flyer"),
        (1, "Test Shadow Reach"),
        (1, "Test Flyer"),
        (9, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [&deck, &deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareBlockers);
    let mut x = Scratch::new();
    let bear = put(&t, &mut s, &mut x, Seat::P0, "Test Bear");
    let shadow = put(&t, &mut s, &mut x, Seat::P0, "Test Shadow");
    let shadow_flyer = put(&t, &mut s, &mut x, Seat::P0, "Test Shadow Flyer");
    let ground_blocker = put(&t, &mut s, &mut x, Seat::P1, "Test Bear");
    let shadow_blocker = put(&t, &mut s, &mut x, Seat::P1, "Test Shadow");
    let flyer = put(&t, &mut s, &mut x, Seat::P1, "Test Flyer");
    let reach = put(&t, &mut s, &mut x, Seat::P1, "Test Shadow Reach");
    for attacker in [bear, shadow, shadow_flyer] {
        s.declare_attacker(s.permanent_at(attacker).unwrap(), Seat::P1);
    }
    assert!(can_block(&s, &t, ground_blocker, bear));
    assert!(!can_block(&s, &t, shadow_blocker, bear));
    assert!(!can_block(&s, &t, ground_blocker, shadow));
    assert!(can_block(&s, &t, shadow_blocker, shadow));
    assert!(!can_block(&s, &t, flyer, shadow_flyer));
    assert!(!can_block(&s, &t, shadow_blocker, shadow_flyer));
    assert!(can_block(&s, &t, reach, shadow_flyer));
}

/// "This creature can block creatures with shadow as though they didn't have shadow."
const BLOCKS_SHADOW: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    when: When::AsUsual,
    what: Governed::BlocksShadow(Objects::This),
});
static WALL: CardDef = CardDef {
    faces: &[Face {
        abilities: &[BLOCKS_SHADOW],
        ..face(Keywords::NONE)
    }],
    ..creature("Test Wall")
};
static SHADOW_WALL: CardDef = CardDef {
    faces: &[Face {
        abilities: &[BLOCKS_SHADOW],
        ..face(Keywords::SHADOW)
    }],
    ..creature("Test Shadow Wall")
};
static WALLS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &SHADOW, &SHADOW_FLYER, &WALL, &SHADOW_WALL]);

/// It blocks creatures with and without shadow, if nothing else stops it. One that has shadow
/// itself blocks nothing: a creature with shadow can't block one without it, and to this one every
/// attacker is one without it.
#[test]
fn a_creature_that_blocks_shadow_blocks_it_only_without_shadow_of_its_own() {
    let deck = [
        (1, "Test Bear"),
        (1, "Test Shadow"),
        (1, "Test Shadow Flyer"),
        (1, "Test Wall"),
        (1, "Test Shadow Wall"),
        (9, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &WALLS, [&deck, &deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareBlockers);
    let mut x = Scratch::new();
    let bear = put(&t, &mut s, &mut x, Seat::P0, "Test Bear");
    let shadow = put(&t, &mut s, &mut x, Seat::P0, "Test Shadow");
    let shadow_flyer = put(&t, &mut s, &mut x, Seat::P0, "Test Shadow Flyer");
    let wall = put(&t, &mut s, &mut x, Seat::P1, "Test Wall");
    let shadow_wall = put(&t, &mut s, &mut x, Seat::P1, "Test Shadow Wall");
    let ground_blocker = put(&t, &mut s, &mut x, Seat::P1, "Test Bear");
    for attacker in [bear, shadow, shadow_flyer] {
        s.declare_attacker(s.permanent_at(attacker).unwrap(), Seat::P1);
        assert!(!can_block(&s, &t, shadow_wall, attacker));
    }
    assert!(can_block(&s, &t, wall, bear));
    assert!(can_block(&s, &t, wall, shadow));
    assert!(!can_block(&s, &t, wall, shadow_flyer));
    assert!(!can_block(&s, &t, ground_blocker, shadow));
}

/// "This creature can block creatures with shadow as though it had shadow."
const AS_THOUGH_SHADOW: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    when: When::AsUsual,
    what: Governed::BlocksAsThoughShadow(Objects::This),
});
static DRYAD: CardDef = CardDef {
    faces: &[Face {
        abilities: &[AS_THOUGH_SHADOW],
        ..face(Keywords::NONE)
    }],
    ..creature("Test Dryad")
};
static SHADOW_DRYAD: CardDef = CardDef {
    faces: &[Face {
        abilities: &[AS_THOUGH_SHADOW],
        ..face(Keywords::SHADOW)
    }],
    ..creature("Test Shadow Dryad")
};
static DRYADS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &SHADOW, &SHADOW_FLYER, &DRYAD, &SHADOW_DRYAD]);

/// Of creatures with shadow alone, it blocks as one with shadow does. So it blocks one without it
/// unless it really has shadow, and never one that flies too.
#[test]
fn a_creature_that_blocks_as_though_it_had_shadow_blocks_both_kinds() {
    let deck = [
        (1, "Test Bear"),
        (1, "Test Shadow"),
        (1, "Test Shadow Flyer"),
        (1, "Test Dryad"),
        (1, "Test Shadow Dryad"),
        (9, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &DRYADS, [&deck, &deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareBlockers);
    let mut x = Scratch::new();
    let [bear, shadow, flyer] = ["Test Bear", "Test Shadow", "Test Shadow Flyer"].map(|name| {
        let slot = put(&t, &mut s, &mut x, Seat::P0, name);
        s.declare_attacker(s.permanent_at(slot).unwrap(), Seat::P1);
        slot
    });
    let dryad = put(&t, &mut s, &mut x, Seat::P1, "Test Dryad");
    let shadow_dryad = put(&t, &mut s, &mut x, Seat::P1, "Test Shadow Dryad");
    let blocks = |blocker| [bear, shadow, flyer].map(|slot| can_block(&s, &t, blocker, slot));
    assert_eq!(blocks(dryad), [true, true, false]);
    assert_eq!(blocks(shadow_dryad), [false, true, false]);
}
