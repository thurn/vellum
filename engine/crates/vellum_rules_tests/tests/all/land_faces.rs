//! Playing either face of a modal double-faced card whose faces are both lands (see CR 712.9),
//! as the Pathways are, with test-only cards: which faces are offered, that a permission for some
//! lands covers only the faces it accepts, and that a face that asks for something as it enters
//! is the one that then enters.

use vellum_card::definition::Shape;
use vellum_card::{
    Ability, CardDef, Face, Filter, Governed, ManaColor, ManaCost, ManaSet, Players, Replacement,
    RuleChange, Supertypes, Types, When, Zone as CardZone, card, card_with_shape,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// A land with "{T}: Add {W}." whose back is a legendary land with "{T}: Add {B}." and "As this
/// land enters, you may pay 2 life. If you don't, it enters tapped."
static PATHWAY: CardDef = card_with_shape(
    "Test Pathway",
    Shape::Modal,
    &[
        Face::EMPTY
            .types(Types::LAND)
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
        Face::EMPTY
            .types(Types::LAND)
            .supertypes(Supertypes::LEGENDARY)
            .abilities(&[
                Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
                Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
            ]),
    ],
);

/// "You may play historic lands from your graveyard."
static HISTORIAN: CardDef = card(
    "Test Historian",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: CardZone::Graveyard,
                lands: Filter::Historic,
            },
            when: When::AsUsual,
        })])],
);

/// "You may play lands from the top of your library."
static DIGGER: CardDef = card(
    "Test Digger",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(CardZone::Library),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PATHWAY, &HISTORIAN, &DIGGER]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Pathway"),
    (2, "Test Historian"),
    (2, "Test Digger"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The play of the back face of the card in `slot`.
fn back(slot: Slot) -> Opt {
    Opt::PlayLandFace {
        slot,
        face: FaceIx::BACK,
    }
}

/// Whether the open decision offers the front and the back of the card in `slot` as land plays.
fn offered(g: &mut Game, slot: Slot) -> (bool, bool) {
    let d = g.current();
    (
        index_of(&d, Opt::PlayLand(slot)).is_some(),
        index_of(&d, back(slot)).is_some(),
    )
}

#[test]
fn either_land_face_may_be_played_and_uses_the_land_play() {
    let mut g = game();
    let first = g.give(g.me, "Test Pathway", Zone::Hand);
    let second = g.give(g.me, "Test Land", Zone::Hand);
    assert_eq!(offered(&mut g, first), (true, true));
    assert_eq!(
        offered(&mut g, second),
        (true, false),
        "a land with one face has one way"
    );
    g.pick(Opt::PlayLand(first));
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(first).face(), FaceIx::FRONT);
    let third = g.give(g.me, "Test Pathway", Zone::Hand);
    assert_eq!(offered(&mut g, third), (false, false), "one land each turn");
}

#[test]
fn the_back_face_asks_its_own_question_and_then_enters() {
    for (pays, life) in [(true, 18), (false, 20)] {
        let mut g = game();
        let land = g.give(g.me, "Test Pathway", Zone::Hand);
        g.pick(back(land));
        assert_eq!(g.current().kind, DecisionKind::YesNo);
        g.pick(if pays { Opt::Yes } else { Opt::No });
        assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(land).face(), FaceIx::BACK);
        assert_eq!(g.s.object(land).is_tapped(), !pays);
        assert_eq!(g.s.player(g.me).life(), life);
    }
}

#[test]
fn a_permission_for_some_lands_covers_only_the_faces_it_accepts() {
    let mut g = game();
    let land = g.give(g.me, "Test Pathway", Zone::Graveyard);
    assert_eq!(offered(&mut g, land), (false, false));
    g.give(g.me, "Test Historian", Zone::Battlefield);
    // Only the back is legendary.
    assert_eq!(offered(&mut g, land), (false, true));
    g.pick(back(land));
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(land).face(), FaceIx::BACK);
}

#[test]
fn both_faces_may_be_played_from_the_top_of_a_library() {
    let mut g = game();
    g.give(g.me, "Test Digger", Zone::Battlefield);
    let land = g.on_top(g.me, "Test Pathway");
    assert_eq!(offered(&mut g, land), (true, true));
}
