//! "If a creature card with flying was exiled with this creature's delve ability, this creature has
//! flying." ([`LentFrom::DelvePayment`]): the spell records what the cards print as delve exiles
//! them (see CR 601.2h), and the permanent it becomes keeps that record (see CR 400.7d).

use vellum_card::prelude::*;
use vellum_kernel::SlotId as _;
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const ALL_ASKED: Keywords = LentFrom::DELVE_KEYWORDS;

static FLAYER: CardDef = card(
    "Test Flayer",
    &[Face {
        cost: mana("{3}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::CREATURE)
    .power_toughness(4, 4)
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::BorrowKeywords {
            keywords: ALL_ASKED,
            from: &LentFrom::DelvePayment,
        }],
    })])],
);

/// Delve with no ability that reads what it exiled.
static ANGLER: CardDef = card(
    "Test Angler",
    &[Face {
        cost: mana("{3}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::CREATURE)
    .power_toughness(5, 5)
    .keywords(Keywords::DELVE)],
);

/// Flying, lifelink and a hexproof ability that names a quality, with menace, which no delve
/// payment lends.
static ANGEL: CardDef = card(
    "Test Angel",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(
            Keywords::FLYING
                .union(Keywords::LIFELINK)
                .union(Keywords::MENACE)
                .union(Keywords::HEXPROOF_FROM_BLACK),
        )],
);

/// A creature that has haste only while its own static ability gives it.
static RUSHER: CardDef = card(
    "Test Rusher",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        })])],
);

static TRAMPLER: CardDef = card(
    "Test Trampler",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(Keywords::TRAMPLE)],
);

/// A noncreature card with keywords, as a Vehicle card is.
static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .power_toughness(2, 2)
        .keywords(Keywords::VIGILANCE)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FLAYER, &ANGLER, &ANGEL, &RUSHER, &TRAMPLER, &VEHICLE,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Flayer"),
    (4, "Test Angler"),
    (4, "Test Angel"),
    (4, "Test Rusher"),
    (4, "Test Trampler"),
    (4, "Test Vehicle"),
];

/// What the Angel lends.
const LENT: Keywords = Keywords::FLYING
    .union(Keywords::LIFELINK)
    .union(Keywords::HEXPROOF_FROM_BLACK);

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` with delve, exiling exactly `cards`, which are all of the
/// graveyard, and stops with the spell on the stack.
fn delve(g: &mut Game, name: &str, cards: &[&str]) -> (Slot, Vec<Slot>) {
    let me = g.me;
    let exiled: Vec<Slot> = (cards.iter())
        .map(|card| g.give(me, card, Zone::Graveyard))
        .collect();
    let spell = g.give(me, name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    for &slot in &exiled {
        assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    }
    (spell, exiled)
}

/// The keywords the permanent in `slot` has of those a delve payment can lend.
fn has(g: &mut Game, slot: Slot) -> Keywords {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    g.s.check_invariants(&g.t).unwrap();
    Keywords(g.s.keywords(&g.t, slot).0 & ALL_ASKED.0)
}

fn put(g: &mut Game, slot: Slot, zone: Zone) {
    g.s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
}

#[test]
fn the_permanent_has_the_printed_keywords_of_each_creature_card() {
    let mut g = game();
    // A creature card in exile that delve did not put there.
    let unrelated = g.give(g.me, "Test Trampler", Zone::Exile);
    let (spell, _) = delve(
        &mut g,
        "Test Flayer",
        &["Test Angel", "Test Vehicle", "Test Rusher"],
    );
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(unrelated).zone(), Zone::Exile);
    // No vigilance, which a noncreature card has, no haste, which a static ability gives, no
    // trample, whose card another effect exiled, and no menace, which the ability does not name.
    assert_eq!(has(&mut g, spell), LENT);
    assert!(!g.s.keywords(&g.t, spell).contains(Keywords::MENACE));
}

#[test]
fn only_the_cards_picked_for_part_of_the_generic_mana_count() {
    let mut g = game();
    let me = g.me;
    for _ in 0..2 {
        g.give(me, "Test Land", Zone::Battlefield);
    }
    let angel = g.give(me, "Test Angel", Zone::Graveyard);
    let trampler = g.give(me, "Test Trampler", Zone::Graveyard);
    let spell = g.give(me, "Test Flayer", Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Object(trampler));
    assert_eq!(g.s.object(angel).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(trampler).zone(), Zone::Exile);
    g.pass_both();
    assert_eq!(has(&mut g, spell), Keywords::TRAMPLE);
}

#[test]
fn moving_the_exiled_cards_changes_nothing() {
    let mut g = game();
    let (spell, exiled) = delve(&mut g, "Test Flayer", &["Test Angel"; 3]);
    // One leaves exile before the spell resolves, and the others afterwards.
    put(&mut g, exiled[0], Zone::Graveyard);
    g.pass_both();
    assert_eq!(has(&mut g, spell), LENT);
    put(&mut g, exiled[1], Zone::Hand);
    put(&mut g, exiled[2], Zone::Battlefield);
    assert_eq!(has(&mut g, spell), LENT);
}

#[test]
fn a_new_object_and_another_flayer_have_none_of_them() {
    let mut g = game();
    let me = g.me;
    let (spell, _) = delve(&mut g, "Test Flayer", &["Test Angel"; 3]);
    g.pass_both();
    let other = g.give(me, "Test Flayer", Zone::Battlefield);
    assert_eq!(has(&mut g, other), Keywords::NONE);
    assert_eq!(has(&mut g, spell), LENT);
    // A second one that paid with other cards has theirs.
    let (second, _) = delve(&mut g, "Test Flayer", &["Test Trampler"; 3]);
    g.pass_both();
    assert_eq!(has(&mut g, second), Keywords::TRAMPLE);
    assert_eq!(has(&mut g, spell), LENT);
    // Exiled and returned, it is an object that no spell became (see CR 400.7).
    put(&mut g, spell, Zone::Exile);
    put(&mut g, spell, Zone::Battlefield);
    assert_eq!(has(&mut g, spell), Keywords::NONE);
    assert_eq!(has(&mut g, second), Keywords::TRAMPLE);
}

#[test]
fn a_spell_that_leaves_the_stack_forgets_its_payment() {
    let mut g = game();
    let (spell, _) = delve(&mut g, "Test Flayer", &["Test Angel"; 3]);
    assert_eq!(g.s.delved_keywords(spell), LENT);
    g.s.take_top_of_stack();
    put(&mut g, spell, Zone::Graveyard);
    assert_eq!(g.s.memos(spell).iter().count(), 0);
    put(&mut g, spell, Zone::Battlefield);
    assert_eq!(has(&mut g, spell), Keywords::NONE);
}

#[test]
fn a_spell_that_does_not_read_them_records_nothing() {
    let mut g = game();
    let (spell, _) = delve(&mut g, "Test Angler", &["Test Angel"; 3]);
    assert_eq!(g.s.memos(spell).iter().count(), 0);
    g.pass_both();
    assert_eq!(g.s.memos(spell).iter().count(), 0);
    assert_eq!(has(&mut g, spell), Keywords::NONE);
}

/// The record is game state that survives the state moving to `Large`, as every memo does when a
/// game outgrows `Small`.
#[test]
fn the_record_survives_widening() {
    let mut g = game();
    let (spell, _) = delve(&mut g, "Test Flayer", &["Test Angel"; 3]);
    g.pass_both();
    assert_eq!(has(&mut g, spell), LENT);
    let large = g.s.widen();
    let wide = (large.battlefield().iter().copied())
        .find(|slot| slot.index() == spell.index())
        .expect("the permanent");
    assert_eq!(large.delved_keywords(wide), LENT);
}
