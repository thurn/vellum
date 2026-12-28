//! "Each nontoken creature you control gets +1/+1 for each other creature you control with the same
//! name as that creature.": an amount counted apart for each creature the ability affects
//! ([CR 201.2a]): "An object with no name doesn't have the same name as any other object, including
//! another object with no name."
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a

mod mana;

use vellum_card::prelude::*;
use vellum_kernel::memos::{LinkKind, Memo};

use super::LAND;
use super::cast::{BEAR, Game, ISLAND};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Profile};

const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

static NAMESAKES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SameNameAs(&Objects::Those),
]))));

static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(&NAMESAKES, &NAMESAKES)],
        })])],
);

/// "The number of other creatures you control", said of each creature that gets the bonus.
static OTHERS: Amount = Amount::Count(&Objects::ExceptThose(&YOUR_CREATURES));

static BANNER: CardDef = card(
    "Test Banner",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(&OTHERS, &OTHERS)],
        })])],
);

/// "For each +1/+1 counter on other creatures you control", said of each creature that gets the
/// bonus.
static COUNTERS_ON_OTHERS: Amount =
    Amount::Counters(Objects::ExceptThose(&YOUR_CREATURES), CounterKind::PlusOne);

static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &COUNTERS_ON_OTHERS,
                &COUNTERS_ON_OTHERS,
            )],
        })])],
);

/// "Equipped creature gets +1/+1 for each other creature you control that shares a creature type
/// with it", said here of each creature you control.
static KIN: Amount = Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SharesCreatureTypeWithObjects(&Objects::Those),
]))));

static HEARTH: CardDef = card(
    "Test Hearth",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::plus_pt_by(&KIN, &KIN)],
        })])],
);

/// "Each creature you control is a Goblin in addition to its other types."
static WARREN: CardDef = card(
    "Test Warren",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Goblin)],
        })])],
);

/// A 1/1 creature with these creature types.
const fn one_one(subtypes: Subtypes, keywords: Keywords) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(subtypes)
        .keywords(keywords)
        .power_toughness(1, 1)
}

static HUMAN_SHAMAN: CardDef = card(
    "Test Seer",
    &[one_one(
        Subtypes::of(&[Subtype::Human, Subtype::Shaman]),
        Keywords::NONE,
    )],
);
static HUMAN_WARRIOR: CardDef = card(
    "Test Guard",
    &[one_one(
        Subtypes::of(&[Subtype::Human, Subtype::Warrior]),
        Keywords::NONE,
    )],
);
static GOBLIN_SHAMAN: CardDef = card(
    "Test Hexer",
    &[one_one(
        Subtypes::of(&[Subtype::Goblin, Subtype::Shaman]),
        Keywords::NONE,
    )],
);
static CHANGELING: CardDef = card(
    "Test Mimic",
    &[one_one(
        Subtypes::every(Types::CREATURE),
        Keywords::CHANGELING,
    )],
);

/// "Equipped creature gets +1/+1 for each land on the battlefield with the same name as the exiled
/// card."
static NAMED_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::SameNameAs(&Objects::ExiledWithThis),
])));

static SCYTHE: CardDef = card(
    "Test Scythe",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&NAMED_LANDS, &NAMED_LANDS)],
        })])],
);

static OX: CardDef = card(
    "Test Ox",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &OX,
    &MIRROR,
    &BANNER,
    &SHRINE,
    &HEARTH,
    &WARREN,
    &HUMAN_SHAMAN,
    &HUMAN_WARRIOR,
    &GOBLIN_SHAMAN,
    &CHANGELING,
    &SCYTHE,
    &ISLAND,
]);

const TRIBES: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Ox"),
    (3, "Test Seer"),
    (2, "Test Guard"),
    (2, "Test Hexer"),
    (3, "Test Mimic"),
    (1, "Test Hearth"),
    (1, "Test Warren"),
];

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (4, "Test Ox"),
    (2, "Test Mirror"),
    (1, "Test Banner"),
    (1, "Test Shrine"),
];

const SCYTHES: &Decklist = &[
    (20, "Test Land"),
    (10, "Test Island"),
    (4, "Test Ox"),
    (4, "Test Scythe"),
];

/// Links `card` to the Equipment in `scythe` as the card exiled with it.
fn exiled_with(g: &mut Game, scythe: Slot, card: Slot) {
    let link = Memo::linked(LinkKind::ExiledWith, g.s.object_ref(scythe));
    g.s.remember(card, link).unwrap();
}

/// What the mirrors add to the power of the creature in `slot`, printed with power `printed`.
fn bonus(g: &mut Game, slot: Slot, printed: i32) -> i32 {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let derived = g.s.derived(slot);
    assert_eq!(derived.power, derived.toughness);
    i32::from(derived.power) - printed
}

#[test]
fn each_creature_counts_the_others_with_its_own_name() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bears = [(); 3].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    // An opponent's creature counts for nobody else and gets nothing.
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    for bear in bears {
        assert_eq!(bonus(&mut g, bear, 2), 2);
    }
    assert_eq!(bonus(&mut g, ox, 3), 0);
    assert_eq!(bonus(&mut g, theirs, 2), 0);

    // Each of two such permanents counts once.
    let second = g.give(me, "Test Ox", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bears[0], 2), 4);
    assert_eq!(bonus(&mut g, ox, 3), 2);
    assert_eq!(bonus(&mut g, second, 3), 2);
}

#[test]
fn a_creature_that_leaves_is_counted_no_more() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let first = g.give(me, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Mirror", Zone::Battlefield);
    assert_eq!(bonus(&mut g, first, 2), 1);
    let gone = g.give(me, "Test Bear", Zone::Battlefield);
    assert_eq!(bonus(&mut g, first, 2), 2);
    g.s.move_object(
        &mut Sink::off(),
        gone,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert_eq!(bonus(&mut g, first, 2), 1);
}

/// The creature that gets the bonus is left out, and not the permanent with the ability.
#[test]
fn each_creature_counts_the_other_creatures() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Banner", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bear, 2), 0);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    assert_eq!(bonus(&mut g, bear, 2), 1);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    assert_eq!(bonus(&mut g, theirs, 2), 0);
}

/// Each creature that gets the bonus leaves out its own counters and no others, and a counter
/// put on another creature later counts at once.
#[test]
fn each_creature_counts_the_counters_on_the_others() {
    fn put(g: &mut Game, slot: Slot, count: u8) {
        let object = g.s.current(g.s.object_ref(slot)).unwrap();
        let _added = (g.s.add_counters(object, CounterKind::PlusOne, count, false)).unwrap();
    }
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Shrine", Zone::Battlefield);
    put(&mut g, theirs, 4);
    put(&mut g, bear, 1);
    // The counter itself, and none from the ox.
    assert_eq!(bonus(&mut g, bear, 2), 1);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    assert_eq!(bonus(&mut g, theirs, 2), 4);
    put(&mut g, bear, 1);
    put(&mut g, ox, 1);
    assert_eq!(bonus(&mut g, bear, 2), 3);
    assert_eq!(bonus(&mut g, ox, 3), 3);
}

/// A creature counts once however many creature types it shares, and only its controller's
/// creatures do. A creature with no creature type shares none, not even with another like it.
#[test]
fn each_creature_counts_the_others_that_share_a_creature_type() {
    let mut g = Game::with(&CARDS, TRIBES, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let seers = [(); 2].map(|()| g.give(me, "Test Seer", Zone::Battlefield));
    let guard = g.give(me, "Test Guard", Zone::Battlefield);
    let hexer = g.give(me, "Test Hexer", Zone::Battlefield);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    g.give(me, "Test Ox", Zone::Battlefield);
    let theirs = g.give(them, "Test Seer", Zone::Battlefield);
    g.give(me, "Test Hearth", Zone::Battlefield);
    assert_eq!(bonus(&mut g, seers[0], 1), 3);
    assert_eq!(bonus(&mut g, guard, 1), 2);
    assert_eq!(bonus(&mut g, hexer, 1), 2);
    assert_eq!(bonus(&mut g, ox, 3), 0);
    assert_eq!(bonus(&mut g, theirs, 1), 0);
}

/// A changeling has every creature type, and two of them share those.
#[test]
fn a_changeling_shares_a_creature_type_with_any_creature_that_has_one() {
    let mut g = Game::with(&CARDS, TRIBES, Profile::EXACT);
    let me = g.me;
    let mimic = g.give(me, "Test Mimic", Zone::Battlefield);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    g.give(me, "Test Hearth", Zone::Battlefield);
    assert_eq!(bonus(&mut g, mimic, 1), 0);
    g.give(me, "Test Mimic", Zone::Battlefield);
    assert_eq!(bonus(&mut g, mimic, 1), 1);
    g.give(me, "Test Guard", Zone::Battlefield);
    assert_eq!(bonus(&mut g, mimic, 1), 2);
    assert_eq!(bonus(&mut g, ox, 3), 0);
}

/// Layer 4 gives the creature types that layer 7 counts by, whichever permanent came first.
#[test]
fn a_creature_type_that_an_effect_adds_is_shared() {
    let mut g = Game::with(&CARDS, TRIBES, Profile::EXACT);
    let me = g.me;
    let guard = g.give(me, "Test Guard", Zone::Battlefield);
    let hexer = g.give(me, "Test Hexer", Zone::Battlefield);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    g.give(me, "Test Hearth", Zone::Battlefield);
    assert_eq!(bonus(&mut g, guard, 1), 0);
    g.give(me, "Test Warren", Zone::Battlefield);
    assert_eq!(bonus(&mut g, guard, 1), 2);
    assert_eq!(bonus(&mut g, hexer, 1), 2);
    assert_eq!(bonus(&mut g, ox, 3), 2);
}

/// Every player's lands count, the bonus follows a land that enters or leaves, and with no card
/// exiled there is none.
#[test]
fn an_equipment_counts_the_lands_with_the_name_of_its_exiled_card() {
    let mut g = Game::with(&CARDS, SCYTHES, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let ox = g.give(me, "Test Ox", Zone::Battlefield);
    let scythe = g.give(me, "Test Scythe", Zone::Battlefield);
    g.s.board().attach(scythe, ox);
    g.give(me, "Test Land", Zone::Battlefield);
    assert_eq!(bonus(&mut g, ox, 3), 0, "no card was found");
    let card = g.give(me, "Test Land", Zone::Exile);
    exiled_with(&mut g, scythe, card);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    let theirs = g.give(them, "Test Land", Zone::Battlefield);
    g.give(me, "Test Island", Zone::Battlefield);
    assert_eq!(bonus(&mut g, ox, 3), 2);
    let gone = |g: &mut Game, slot| {
        g.s.move_object(
            &mut Sink::off(),
            slot,
            Zone::Graveyard,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    };
    gone(&mut g, theirs);
    assert_eq!(bonus(&mut g, ox, 3), 1);
    gone(&mut g, card);
    assert_eq!(bonus(&mut g, ox, 3), 0, "the card has left exile");
}

/// The bonus goes with the Equipment, and each of two reads its own exiled card.
#[test]
fn each_equipment_reads_the_card_exiled_with_itself() {
    let mut g = Game::with(&CARDS, SCYTHES, Profile::EXACT);
    let me = g.me;
    let oxen = [(); 2].map(|()| g.give(me, "Test Ox", Zone::Battlefield));
    let scythes = [(); 2].map(|()| g.give(me, "Test Scythe", Zone::Battlefield));
    for (scythe, name) in scythes.into_iter().zip(["Test Land", "Test Island"]) {
        let card = g.give(me, name, Zone::Exile);
        exiled_with(&mut g, scythe, card);
        g.s.board().attach(scythe, oxen[0]);
    }
    for name in ["Test Land", "Test Land", "Test Land", "Test Island"] {
        g.give(me, name, Zone::Battlefield);
    }
    assert_eq!(bonus(&mut g, oxen[0], 3), 4);
    assert_eq!(bonus(&mut g, oxen[1], 3), 0);
    g.s.board().attach(scythes[0], oxen[1]);
    assert_eq!(bonus(&mut g, oxen[0], 3), 1);
    assert_eq!(bonus(&mut g, oxen[1], 3), 3);
}
