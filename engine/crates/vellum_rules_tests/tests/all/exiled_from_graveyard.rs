//! "When this artifact enters, exile all creature cards from your graveyard until this artifact
//! leaves the battlefield" (CR 610.3), and "until end of turn, you may cast a creature spell from
//! among cards exiled with this artifact without paying its mana cost": one spell for each
//! resolution, and a creature card's Adventure is no creature spell.

use vellum_card::ObjectAbility;
use vellum_card::definition::{Shape, card_with_shape};
use vellum_card::effect::build::{
    cards_in, creature, destroy, exile_until_this_leaves, permanents, permit_cast, you,
};
use vellum_card::prelude::{
    Ability, CardDef, CastTerms, Castings, Cost, Duration, Face, FaceIx, Filter, Objects, Subtype,
    Subtypes, Types, Zone as CardZone, card, mana,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "{0}: Exile all creature cards from your graveyard until this artifact leaves the battlefield."
/// "{0}: Until end of turn, you may cast a creature spell from among cards exiled with this
/// artifact without paying its mana cost."
static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&exile_until_this_leaves(cards_in(
            CardZone::Graveyard,
            &you(),
            creature(),
        ))),
        Ability::activated(Cost::NONE).effect(&permit_cast(
            you(),
            Objects::ExiledWithThis,
            Duration::EndOfTurn,
            CastTerms::FREE.spells(&creature()).once(),
        )),
    ])],
);

/// "Destroy all artifacts."
static RUIN: CardDef = card(
    "Test Ruin",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ARTIFACT))))
        ])],
);

const fn large(name: &'static str) -> CardDef {
    card(name, &[LARGE])
}
const LARGE: Face = Face::EMPTY
    .cost(mana("{7}{G}"))
    .types(Types::CREATURE)
    .power_toughness(7, 7);
static WURM: CardDef = large("Test Wurm");
static BEHEMOTH: CardDef = large("Test Behemoth");

/// A creature with an instant as its Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Errant",
    Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{5}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Errand")
            .cost(mana("{5}"))
            .types(Types::INSTANT)
            .subtypes(Subtypes::of(&[Subtype::Adventure]))
            .abilities(&[Ability::spell()])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

static CARDS: CardTable = CardTable::new(&[&SHRINE, &RUIN, &WURM, &BEHEMOTH, &ERRANT, &LAND]);

const DECK: &Decklist = &[
    (4, "Test Shrine"),
    (4, "Test Ruin"),
    (4, "Test Wurm"),
    (4, "Test Behemoth"),
    (4, "Test Errant"),
    (20, "Test Land"),
];

/// Activates the ability of `shrine` with this index and lets it resolve.
fn activate(g: &mut Game, shrine: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot: shrine,
        ability: ObjectAbility::own(ability),
    });
    g.pass_both();
}

/// A game with a shrine that exiled the cards of these names from `g.me`'s graveyard.
fn exiled<const N: usize>(names: [&str; N]) -> (Game, Slot, [Slot; N]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shrine = g.give(g.me, "Test Shrine", Zone::Battlefield);
    let cards = names.map(|name| g.give(g.me, name, Zone::Graveyard));
    activate(&mut g, shrine, 0);
    (g, shrine, cards)
}

fn zones<const N: usize>(g: &Game, cards: [Slot; N]) -> [Zone; N] {
    cards.map(|card| g.s.object(card).zone())
}

#[test]
fn cards_exiled_from_a_graveyard_return_to_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shrine = g.give(g.me, "Test Shrine", Zone::Battlefield);
    let mine = ["Test Wurm", "Test Errant"].map(|name| g.give(g.me, name, Zone::Graveyard));
    let land = g.give(g.me, "Test Land", Zone::Graveyard);
    let theirs = g.give(g.them, "Test Wurm", Zone::Graveyard);
    activate(&mut g, shrine, 0);
    assert_eq!(zones(&g, mine), [Zone::Exile; 2]);
    assert_eq!(zones(&g, [land, theirs]), [Zone::Graveyard; 2]);
    let ruin = g.give(g.me, "Test Ruin", Zone::Hand);
    g.pick(cast(ruin));
    g.pass_both();
    assert_eq!(zones(&g, mine), [Zone::Graveyard; 2]);
    // The cards are new objects, which nothing marks (CR 400.7).
    for card in mine {
        assert!(!g.s.memos(card).iter().any(|m| matches!(m, Memo::Marks(_))));
    }
}

#[test]
fn nothing_is_exiled_once_the_artifact_has_left() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shrine = g.give(g.me, "Test Shrine", Zone::Battlefield);
    let wurm = g.give(g.me, "Test Wurm", Zone::Graveyard);
    g.pick(Opt::Activate {
        slot: shrine,
        ability: ObjectAbility::own(0),
    });
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        shrine,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(wurm).zone(), Zone::Graveyard);
}

#[test]
fn one_creature_spell_is_cast_for_nothing() {
    let (mut g, shrine, [wurm, behemoth]) = exiled(["Test Wurm", "Test Behemoth"]);
    assert!(!g.offers_cast(wurm));
    activate(&mut g, shrine, 1);
    assert!(g.offers_cast(wurm) && g.offers_cast(behemoth));
    g.pick(cast(wurm));
    g.pass_both();
    assert_eq!(
        zones(&g, [wurm, behemoth]),
        [Zone::Battlefield, Zone::Exile]
    );
    assert!(!g.offers_cast(behemoth));
    // Each resolution allows a spell of its own.
    activate(&mut g, shrine, 1);
    assert!(g.offers_cast(behemoth));
    // The creature that was cast is no longer exiled with the artifact.
    let ruin = g.give(g.me, "Test Ruin", Zone::Hand);
    g.pick(cast(ruin));
    g.pass_both();
    assert_eq!(
        zones(&g, [wurm, behemoth]),
        [Zone::Battlefield, Zone::Graveyard]
    );
    assert!(!g.offers_cast(behemoth));
}

#[test]
fn an_adventure_is_no_creature_spell() {
    let (mut g, shrine, [errant]) = exiled(["Test Errant"]);
    activate(&mut g, shrine, 1);
    let d = g.current();
    assert!(index_of(&d, cast(errant)).is_some());
    let adventure = Opt::cast(errant, FaceIx::BACK, Castings::NONE);
    assert!(index_of(&d, adventure).is_none());
}

/// The permission of `"Test Shrine"` is no change to the cards, so it also covers those exiled with
/// the artifact after it began (see
/// [CR 611.2c](https://yawgatog.com/resources/magic-rules/#R6112c)), as when it resolves above the
/// ability that exiles them.
#[test]
fn a_card_exiled_after_the_permission_began_is_covered_by_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shrine = g.give(g.me, "Test Shrine", Zone::Battlefield);
    let other = g.give(g.me, "Test Shrine", Zone::Battlefield);
    let first = g.give(g.me, "Test Wurm", Zone::Graveyard);
    activate(&mut g, shrine, 1);
    assert!(!g.offers_cast(first));
    activate(&mut g, shrine, 0);
    assert!(g.offers_cast(first));
    // A card exiled later still shares the limit of one spell with the first.
    let second = g.give(g.me, "Test Behemoth", Zone::Graveyard);
    activate(&mut g, shrine, 0);
    assert!(g.offers_cast(first) && g.offers_cast(second));
    assert_eq!(g.s.cast_permissions().count(), 2);
    // Another artifact's cards are not exiled with this one.
    let elsewhere = g.give(g.me, "Test Errant", Zone::Graveyard);
    activate(&mut g, other, 0);
    assert!(!g.offers_cast(elsewhere));
    g.pick(cast(first));
    g.pass_both();
    assert_eq!(zones(&g, [first, second]), [Zone::Battlefield, Zone::Exile]);
    assert!(!g.offers_cast(second));
    // The spell used the permission up, so a card exiled after it gets none.
    let third = g.give(g.me, "Test Wurm", Zone::Graveyard);
    activate(&mut g, shrine, 0);
    assert_eq!(g.s.object(third).zone(), Zone::Exile);
    assert!(!g.offers_cast(third));
}
