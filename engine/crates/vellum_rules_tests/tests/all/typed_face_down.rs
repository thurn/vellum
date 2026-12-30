//! Face-down permanents with characteristics that an effect lists, as "It's a 2/2 Cyberman artifact
//! creature" does (see [CR 708.2a]). One is turned face down where it is
//! ([`FaceDownEffect::TurnFaceDownAs`]), and others are put onto the battlefield so
//! ([`FaceDownWay::TypedArtifactCreature`]). Tested through decisions with test-only cards.
//!
//! [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a

use vellum_card::definition::{Shape, card};
use vellum_card::effect::build::{target, top_of_library};
use vellum_card::{
    Ability, CardDef, Colors, Effect, FACE_DOWN_TYPED_CARDS, Face, FaceDownEffect, FaceDownWay,
    Filter, KeywordEffect, ManaCost, Players, Subtype, TargetSpec, Types, card_with_shape,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const W: ManaCost = ManaCost::new(0, [1, 0, 0, 0, 0, 0]);

/// "Turn target permanent face down. It's a 2/2 Cyberman artifact creature."
static CONVERT: CardDef = card(
    "Test Convert",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::TurnFaceDownAs(
                    target(),
                    FaceDownWay::TypedArtifactCreature(Subtype::Cyberman),
                ),
            )))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Put the top two cards of each opponent's library onto the battlefield face down under your
/// control. They're 2/2 Cyberman artifact creatures."
static BOARD: CardDef = card(
    "Test Board",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::put_face_down_as_typed_artifacts(
                top_of_library(&Players::EachOpponent, 2),
                Subtype::Cyberman,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A white 3/3 for {W}.
static BEAR: CardDef = card("Test White Creature", &[CREATURE]);
const CREATURE: Face = Face {
    types: Types::CREATURE,
    cost: W,
    colors: Colors::WHITE,
    power: Some(3),
    toughness: Some(3),
    has_mana_cost: true,
    ..Face::EMPTY
};

/// A double-faced 3/3.
static TWO_FACED: CardDef = card_with_shape(
    "Test Turning Creature",
    Shape::Transforming,
    &[
        CREATURE.for_shape(Shape::Transforming, FaceIx::FRONT),
        Face {
            name: "Test Turned Creature",
            types: Types::CREATURE,
            power: Some(5),
            toughness: Some(5),
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static CARDS: CardTable = CardTable::new(&[&CONVERT, &BOARD, &BEAR, &TWO_FACED, &LAND]);

fn game() -> Game {
    let deck = &[
        (12, LAND.name),
        (2, CONVERT.name),
        (1, BOARD.name),
        (2, BEAR.name),
        (1, TWO_FACED.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

/// Casts Test Convert at `at` and resolves it.
fn convert(g: &mut Game, at: Slot) {
    let me = g.me;
    let spell = g.give(me, CONVERT.name, Zone::Hand);
    g.pick(cast(spell));
    let d = g.current();
    if d.kind == DecisionKind::Target {
        if index_of(&d, Opt::Object(at)).is_some() {
            g.pick(Opt::Object(at));
        } else {
            g.pick_object(at);
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn assert_cyberman(g: &Game, slot: Slot) {
    let artifact_creature = Types::ARTIFACT.union(Types::CREATURE);
    assert_eq!(g.s.object(slot).face(), FaceIx::DOWN_CYBERMAN);
    assert_eq!((g.s.power(&g.t, slot), g.s.toughness(&g.t, slot)), (2, 2));
    assert_eq!(g.s.types(&g.t, slot), artifact_creature);
    // A copy of it, and what the game remembers of it once it has left, has the same values and
    // says nothing of the hidden card (see CR 708.2).
    let (card, face) = g.s.definition(slot).record(&g.t);
    let recorded = g.t.def(card);
    assert!(std::ptr::eq(recorded, &raw const FACE_DOWN_TYPED_CARDS[0]));
    assert_eq!(face, FaceIx::FRONT);
    assert_eq!(recorded.front().colors, Colors::NONE);
    assert!(!g.s.manifested(slot));
}

/// Everyone saw the creature face up, so both players still know it. It was not manifested, so its
/// mana cost does not turn it up.
#[test]
fn a_creature_turned_down_as_a_cyberman_is_known_and_not_manifested() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, LAND.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    convert(&mut g, bear);
    assert_cyberman(&g, bear);
    assert!(g.s.knows(me, bear) && g.s.knows(them, bear));
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(bear)).is_none(), "{d:?}");
}

/// See [CR 708.2b]: "A face-down permanent can’t be turned face down." So one that is a plain 2/2
/// does not become a Cyberman. A double-faced permanent stays face up (see CR 712.13).
///
/// [CR 708.2b]: https://yawgatog.com/resources/magic-rules/#R7082b
#[test]
fn a_face_down_or_double_faced_permanent_does_not_become_a_cyberman() {
    let mut g = game();
    let me = g.me;
    let plain = g.give(me, BEAR.name, Zone::Battlefield);
    g.s.board().set_face(plain, FaceIx::DOWN);
    convert(&mut g, plain);
    assert_eq!(g.s.object(plain).face(), FaceIx::DOWN);
    let turning = g.give(me, TWO_FACED.name, Zone::Battlefield);
    convert(&mut g, turning);
    assert_eq!(g.s.object(turning).face(), FaceIx::FRONT);
}

/// The cards come from the opponent's library under the caster's control. A double-faced card can
/// enter face down, and only the caster may look at the cards (see CR 708.5): their owner may not.
#[test]
fn cards_from_an_opponents_library_are_seen_by_their_controller_alone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.on_top(them, BEAR.name);
    let turning = g.on_top(them, TWO_FACED.name);
    for slot in [bear, turning] {
        g.s.board().set_known(them, slot, false);
    }
    let spell = g.give(me, BOARD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    for slot in [bear, turning] {
        assert_cyberman(&g, slot);
        assert_eq!(g.s.controller(slot), me);
        assert!(g.s.knows(me, slot), "its controller may look at it");
        assert!(!g.s.knows(them, slot), "its owner may not");
    }
}

/// The definition of a face-down permanent has no name, so it is none of the names that a player
/// may choose (see [CR 201.4]): "the player must choose the name of a card in the Oracle card
/// reference".
///
/// [CR 201.4]: https://yawgatog.com/resources/magic-rules/#R2014
#[test]
fn a_face_down_definition_adds_no_name_to_choose() {
    let g = game();
    let names: Vec<_> = (g.t.names().iter())
        .filter_map(|&number| g.t.chosen_face(number))
        .collect();
    assert!(!names.is_empty());
    let nameless = FACE_DOWN_TYPED_CARDS[0].front();
    assert!(!names.iter().any(|face| std::ptr::eq(*face, nameless)));
}
