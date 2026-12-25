//! Disturb: a transforming card cast from a graveyard with its back face up, with test-only
//! cards.

use vellum_card::card_with_shape;
use vellum_card::definition::Shape;
use vellum_card::effect::build::{counter, target};
use vellum_card::prelude::permanents;
use vellum_card::{LayerSpec, Modification, Words};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, Keywords, ManaCost, Replacement,
    TargetKind, TargetSpec, Types,
};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "Disturb {2}{W}", printed on the front face and listed again on the back face, which is
/// the face cast with it.
static DISTURB: [CastingOption; 1] = [CastingOption::Disturb(ManaCost::new(2, [1, 0, 0, 0, 0, 0]))];

/// The back face's "If this would be put into a graveyard from anywhere, exile it instead."
static EXILE_INSTEAD: Replacement = Replacement::put_into(
    &Filter::Named("Test Disturbed Spirit"),
    Zone::Graveyard,
    Zone::Exile,
);

/// A {1}{W} 1/1 whose back face is a 2/2 flier with no mana cost.
static PHANTOM: CardDef = card_with_shape(
    "Test Disturb Phantom",
    Shape::Transforming,
    &[
        Face {
            types: Types::CREATURE,
            cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
            power: Some(1),
            toughness: Some(1),
            casting: &DISTURB,
            has_mana_cost: true,
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::FRONT),
        Face {
            name: "Test Disturbed Spirit",
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            keywords: Keywords::FLYING,
            casting: &DISTURB,
            abilities: &[Ability::replacing(&EXILE_INSTEAD)],
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

/// "Counter target spell."
static COUNTER: CardDef = vellum_card::card(
    "Test Disturb Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Creatures lose all abilities."
static HUSH: CardDef = vellum_card::card(
    "Test Disturb Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PHANTOM, &COUNTER, &HUSH]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, PHANTOM.name),
    (2, COUNTER.name),
    (2, HUSH.name),
];

/// The disturb option, the first each face lists.
const DISTURBED: Castings = Castings::only(0);

fn disturbed(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::BACK,
        costs: DISTURBED,
    }
}

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

#[test]
fn a_disturbed_spell_is_the_back_face_with_the_front_faces_mana_value_and_enters_transformed() {
    let mut g = game();
    let phantom = g.give(g.me, PHANTOM.name, Zone::Graveyard);
    let decision = g.current();
    assert!(index_of(&decision, cast(phantom)).is_none());
    let front_disturbed = Opt::Cast {
        slot: phantom,
        face: FaceIx::FRONT,
        costs: DISTURBED,
    };
    assert!(index_of(&decision, front_disturbed).is_none());
    assert!(crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me).contains(phantom));
    g.pick(disturbed(phantom));

    let entry = &g.s.stack()[0];
    assert_eq!(entry.face(), FaceIx::BACK);
    assert_eq!(entry.costs(), DISTURBED);
    assert!(g.s.has_name(&g.t, phantom, "Test Disturbed Spirit"));
    assert_eq!(g.s.mana_value(&g.t, phantom), 2);
    // The disturb cost, {2}{W}, used all three lands.
    assert!(!g.offers_cast(phantom));

    g.pass_both();
    assert_eq!(g.s.object(phantom).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(phantom).face(), FaceIx::BACK);
    assert_eq!(g.s.mana_value(&g.t, phantom), 2);
}

#[test]
fn disturb_is_not_offered_from_hand_where_the_front_face_is_cast() {
    let mut g = game();
    let phantom = g.give(g.me, PHANTOM.name, Zone::Hand);
    let decision = g.current();
    assert!(index_of(&decision, cast(phantom)).is_some());
    assert!(index_of(&decision, disturbed(phantom)).is_none());
    g.pick(cast(phantom));
    g.pass_both();
    assert_eq!(g.s.object(phantom).face(), FaceIx::FRONT);
}

#[test]
fn a_countered_disturbed_spell_is_exiled_instead_of_going_to_the_graveyard() {
    let mut g = game();
    let phantom = g.give(g.me, PHANTOM.name, Zone::Graveyard);
    let spell = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(disturbed(phantom));
    g.choose(crate::facade::Choice(0));
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.object(phantom).zone(), Zone::Exile);
    assert!(g.s.zone(ZoneKey::Of(g.me, Zone::Graveyard)).is_empty());
}

fn has_disturb(g: &Game, slot: Slot) -> bool {
    Filter::HasDisturb.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

/// "Card with disturb", read of a card in each zone and of the spell and permanent it becomes.
#[test]
fn only_the_front_face_has_disturb() {
    for zone in [
        Zone::Library,
        Zone::Hand,
        Zone::Graveyard,
        Zone::Exile,
        Zone::Battlefield,
    ] {
        let mut g = game();
        let phantom = g.give(g.me, PHANTOM.name, zone);
        let land = g.give(g.me, LAND.name, zone);
        g.current();
        assert!(has_disturb(&g, phantom), "{zone:?}");
        assert!(!has_disturb(&g, land), "{zone:?}");
    }

    let mut g = game();
    let phantom = g.give(g.me, PHANTOM.name, Zone::Graveyard);
    g.pick(disturbed(phantom));
    assert!(!has_disturb(&g, phantom));
    g.pass_both();
    assert_eq!(g.s.object(phantom).zone(), Zone::Battlefield);
    assert!(!has_disturb(&g, phantom));
}

#[test]
fn a_creature_that_lost_all_abilities_has_no_disturb() {
    let mut g = game();
    let phantom = g.give(g.me, PHANTOM.name, Zone::Battlefield);
    let in_graveyard = g.give(g.me, PHANTOM.name, Zone::Graveyard);
    g.give(g.me, HUSH.name, Zone::Battlefield);
    g.current();
    assert!(!has_disturb(&g, phantom));
    assert!(has_disturb(&g, in_graveyard));
}
