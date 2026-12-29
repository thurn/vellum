//! More Than Meets the Eye: a transforming card cast with its back face up from wherever it may be
//! cast, with test-only cards.

use vellum_card::definition::Shape;
use vellum_card::{RuleChange, card_with_shape};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Players, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "More Than Meets the Eye {W}", which both faces list.
static CONVERT: [CastingOption; 1] = [CastingOption::MoreThanMeetsTheEye(ManaCost::new(
    0,
    [1, 0, 0, 0, 0, 0],
))];

/// A {2}{W} 3/3 whose back face is a Vehicle with living metal and no mana cost.
static ROBOT: CardDef = card_with_shape(
    "Test Converting Robot",
    Shape::Transforming,
    &[
        Face {
            types: Types::ARTIFACT.union(Types::CREATURE),
            cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
            power: Some(3),
            toughness: Some(3),
            casting: &CONVERT,
            has_mana_cost: true,
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::FRONT),
        Face {
            name: "Test Converted Vehicle",
            types: Types::ARTIFACT,
            power: Some(1),
            toughness: Some(3),
            casting: &CONVERT,
            abilities: &[Ability::living_metal()],
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

/// "You may cast spells from your hand without paying their mana costs."
static FREE: CardDef = vellum_card::card(
    "Test Free Casts",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            Filter::Any,
            Some(Zone::Hand),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ROBOT, &FREE]);
const DECK: &Decklist = &[(30, LAND.name), (4, ROBOT.name), (2, FREE.name)];

fn as_face(slot: Slot, face: FaceIx, costs: Castings) -> Opt {
    Opt::Cast { slot, face, costs }
}

fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// One land pays the converted cost, so the card is offered though its mana cost can't be paid.
#[test]
fn a_converted_spell_is_the_back_face_with_the_front_faces_mana_value() {
    let mut g = game(1);
    let robot = g.give(g.me, ROBOT.name, Zone::Hand);
    let decision = g.current();
    assert!(index_of(&decision, cast(robot)).is_none());
    let front = as_face(robot, FaceIx::FRONT, Castings::only(0));
    assert!(index_of(&decision, front).is_none());
    let unpaid = as_face(robot, FaceIx::BACK, Castings::NONE);
    assert!(index_of(&decision, unpaid).is_none());

    g.pick(as_face(robot, FaceIx::BACK, Castings::only(0)));
    assert_eq!(g.s.stack()[0].face(), FaceIx::BACK);
    assert!(g.s.has_name(&g.t, robot, "Test Converted Vehicle"));
    assert_eq!(g.s.mana_value(&g.t, robot), 3);
    g.pass_both();
    assert_eq!(g.s.object(robot).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(robot).face(), FaceIx::BACK);
}

/// "Only one alternative cost can be applied to any one spell as it's being cast" (see
/// CR 118.9a), so a card cast without paying its mana cost has its front face up.
#[test]
fn a_free_cast_is_never_converted() {
    let mut g = game(0);
    g.give(g.me, FREE.name, Zone::Battlefield);
    let robot = g.give(g.me, ROBOT.name, Zone::Hand);
    let decision = g.current();
    assert!(index_of(&decision, as_face(robot, FaceIx::FRONT, Castings::FREE)).is_some());
    for costs in [Castings::NONE, Castings::FREE, Castings::only(0)] {
        assert!(index_of(&decision, as_face(robot, FaceIx::BACK, costs)).is_none());
    }
}

/// A card in a graveyard that nothing lets its owner cast is not offered converted.
#[test]
fn a_card_in_a_graveyard_is_not_cast_converted_without_permission() {
    let mut g = game(3);
    let robot = g.give(g.me, ROBOT.name, Zone::Graveyard);
    assert!(!g.offers_cast(robot));
}
