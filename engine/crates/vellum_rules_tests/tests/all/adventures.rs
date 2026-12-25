//! What has an Adventure ([`Filter::HasAdventure`]), in every zone and of every kind of object, and
//! the count of such cards in exile that a static ability reads.

use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::effect::build::{create_copy, target, you};
use vellum_card::prelude::mana;
use vellum_card::{
    Amount, Comparison, Condition, LayerSpec, Modification, Objects, Players, Subtype, Subtypes,
    Words,
};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Keywords, TargetSpec, Types};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, PlayerSet, Profile};

/// A {0} 2/2 with the {0} instant Test Errand as its Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Errant",
    Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Errand")
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .subtypes(Subtypes::of(&[Subtype::Adventure]))
            .abilities(&[Ability::spell()])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

/// An omen card, whose second face is no Adventure.
static OMEN: CardDef = card_with_shape(
    "Test Omen Creature",
    Shape::Omen,
    &[
        Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2),
        Face::EMPTY
            .named("Test Omen")
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()])
            .for_shape(Shape::Omen, FaceIx::BACK),
    ],
);

/// {0}: "Create a token that's a copy of target creature."
static COPIER: CardDef = card(
    "Test Copier",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&create_copy(you(), target()))])],
);

/// "This creature has haste as long as you own a card in exile that has an Adventure."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::All(&[Filter::Owned(&Players::You), Filter::HasAdventure]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ERRANT, &OMEN, &COPIER, &WATCHER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Errant"),
    (2, "Test Omen Creature"),
    (2, "Test Copier"),
    (2, "Test Watcher"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Whether the object in `slot` has an Adventure, by the filter.
fn has(g: &Game, slot: Slot) -> bool {
    Filter::HasAdventure.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

fn cast(slot: Slot, face: FaceIx) -> Opt {
    Opt::Cast {
        slot,
        face,
        costs: Castings::NONE,
    }
}

#[test]
fn a_card_has_its_adventure_in_every_zone_and_an_omen_card_has_none() {
    let mut g = game();
    for zone in [Zone::Hand, Zone::Graveyard, Zone::Exile, Zone::Battlefield] {
        let errant = g.give(g.me, ERRANT.name, zone);
        assert!(has(&g, errant), "{zone:?}");
    }
    let omen = g.give(g.me, OMEN.name, Zone::Hand);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    assert!(!has(&g, omen) && !has(&g, land));
}

/// The rulings: a spell cast as an Adventure does not itself have one, since it "has only its
/// alternative characteristics" (see CR 716.3b), and cast as a creature the spell has one.
#[test]
fn a_spell_cast_as_an_adventure_does_not_have_one() {
    for (face, expected) in [(FaceIx::FRONT, true), (FaceIx::BACK, false)] {
        let mut g = game();
        let errant = g.give(g.me, ERRANT.name, Zone::Hand);
        g.pick(cast(errant, face));
        assert_eq!(g.s.object(errant).zone(), Zone::Stack);
        assert_eq!(has(&g, errant), expected);
        g.pass_both();
        assert!(has(&g, errant), "it has its normal characteristics again");
    }
}

#[test]
fn a_token_copy_of_a_card_with_an_adventure_has_one() {
    let mut g = game();
    let errant = g.give(g.me, ERRANT.name, Zone::Battlefield);
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier, FaceIx::FRONT));
    g.pass_both();
    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| slot != errant && g.s.object(slot).is_token())
        .expect("a token");
    assert!(has(&g, token));
}

/// See CR 406.3a: "A card exiled face down has no characteristics".
#[test]
fn a_card_exiled_face_down_has_no_adventure_and_is_not_counted() {
    let mut g = game();
    let watcher = g.give(g.me, WATCHER.name, Zone::Battlefield);
    let hasty = |g: &mut Game| {
        g.current();
        g.s.derived(watcher).keywords.contains(Keywords::HASTE)
    };
    assert!(!hasty(&mut g));
    let theirs = g.give(g.them, ERRANT.name, Zone::Exile);
    assert!(has(&g, theirs) && !hasty(&mut g));
    let hidden = g.give(g.me, ERRANT.name, Zone::Exile);
    g.s.turn_face_down_in_exile(hidden, PlayerSet::default(), false);
    assert!(!has(&g, hidden) && !hasty(&mut g));
    let mine = g.give(g.me, ERRANT.name, Zone::Exile);
    assert!(hasty(&mut g));
    g.s.move_object(&mut Sink::off(), mine, Zone::Hand, Place::Top)
        .unwrap();
    assert!(!hasty(&mut g));
}
