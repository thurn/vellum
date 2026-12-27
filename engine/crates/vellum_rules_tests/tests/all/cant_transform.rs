//! "Non-Human Werewolves you control can't transform", as Immerwolf says: a rule change about the
//! permanents a filter accepts (see CR 101.2), read for the controller of the permanent that says
//! it.

use vellum_card::card_with_shape;
use vellum_card::definition::Shape;
use vellum_card::effect::build::{permanents, target, transform};
use vellum_card::prelude::{
    Ability, CardDef, Face, FaceIx, Filter, Governed, ManaCost, Players, RuleChange, Subtype,
    Subtypes, TargetKind, TargetSpec, Types, When, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2);

static KEEPER_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Transform(permanents(Filter::All(&[
        Filter::Not(&Filter::Subtype(Subtype::Human)),
        Filter::Subtype(Subtype::Werewolf),
        Filter::Whose(&Players::You),
    ]))),
    when: When::Never,
};

/// A Wolf that says it, and has a back face of its own.
static KEEPER: CardDef = card_with_shape(
    "Test Keeper",
    Shape::Transforming,
    &[
        BODY.named("Test Keeper")
            .subtypes(Subtypes::of(&[Subtype::Wolf]))
            .abilities(&[Ability::rule_change(&KEEPER_RULE)])
            .for_shape(Shape::Transforming, FaceIx::FRONT),
        BODY.named("Test Turned Keeper")
            .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static WEREWOLF: CardDef = card_with_shape(
    "Test Werewolf",
    Shape::Transforming,
    &[
        BODY.named("Test Werewolf")
            .subtypes(Subtypes::of(&[Subtype::Werewolf]))
            .for_shape(Shape::Transforming, FaceIx::FRONT),
        BODY.named("Test Turned Werewolf")
            .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static VILLAGER: CardDef = card_with_shape(
    "Test Villager",
    Shape::Transforming,
    &[
        BODY.named("Test Villager")
            .subtypes(Subtypes::of(&[Subtype::Human, Subtype::Werewolf]))
            .for_shape(Shape::Transforming, FaceIx::FRONT),
        BODY.named("Test Turned Villager")
            .subtypes(Subtypes::of(&[Subtype::Werewolf]))
            .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

/// "Transform target creature."
static TURN: CardDef = card(
    "Test Turn",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&transform(target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &KEEPER, &WEREWOLF, &VILLAGER, &TURN]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, KEEPER.name),
    (2, WEREWOLF.name),
    (2, VILLAGER.name),
    (8, TURN.name),
];

/// The starting player has `creature` transformed, and gives which face is up after that.
fn turned(g: &mut Game, creature: Slot) -> FaceIx {
    let spell = g.give(g.me, TURN.name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(creature);
    }
    g.pass_both();
    g.s.object(creature).face()
}

fn game() -> (Game, Seat, Seat) {
    let g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    (g, me, them)
}

#[test]
fn only_the_permanents_the_filter_accepts_keep_their_face() {
    let (mut g, me, them) = game();
    let keeper = g.give(me, KEEPER.name, Zone::Battlefield);
    let mine = g.give(me, WEREWOLF.name, Zone::Battlefield);
    let villager = g.give(me, VILLAGER.name, Zone::Battlefield);
    let theirs = g.give(them, WEREWOLF.name, Zone::Battlefield);
    assert_eq!(turned(&mut g, mine), FaceIx::FRONT);
    assert_eq!(turned(&mut g, theirs), FaceIx::BACK);
    // A Human Werewolf transforms, and its other face, no Human, then stays up.
    assert_eq!(turned(&mut g, villager), FaceIx::BACK);
    assert_eq!(turned(&mut g, villager), FaceIx::BACK);
    // What says it of others may transform, and says it no longer.
    assert_eq!(turned(&mut g, keeper), FaceIx::BACK);
    assert_eq!(turned(&mut g, mine), FaceIx::BACK);
}

#[test]
fn a_permanent_transforms_once_what_barred_it_has_left() {
    let (mut g, me, _) = game();
    let keeper = g.give(me, KEEPER.name, Zone::Battlefield);
    let mine = g.give(me, WEREWOLF.name, Zone::Battlefield);
    assert_eq!(turned(&mut g, mine), FaceIx::FRONT);
    g.s.move_object(&mut Sink::off(), keeper, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(turned(&mut g, mine), FaceIx::BACK);
}
