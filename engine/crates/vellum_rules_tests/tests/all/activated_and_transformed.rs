//! Whether a permanent was activated this turn ([`Filter::ActivatedThisTurn`]), which objects are
//! double-faced ([`Filter::DoubleFaced`]) and which permanents are transformed
//! ([`Filter::Transformed`]).

use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::effect::build::{create_copy, destroy, gain_life, target, you};
use vellum_card::prelude::mana;
use vellum_card::{ObjectAbility, Words};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, Face, FaceIx, ManaColor, ManaSet, TargetSpec, Types,
};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const fn bear(name: &'static str) -> Face {
    Face::EMPTY
        .named(name)
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
}

static WEREWOLF: CardDef = card_with_shape(
    "Test Werewolf",
    Shape::Transforming,
    &[
        bear("Test Werewolf").for_shape(Shape::Transforming, FaceIx::FRONT),
        bear("Test Howler").for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static MODAL: CardDef = card_with_shape(
    "Test Modal",
    Shape::Modal,
    &[
        bear("Test Modal").for_shape(Shape::Modal, FaceIx::FRONT),
        bear("Test Modal Back").for_shape(Shape::Modal, FaceIx::BACK),
    ],
);

/// A planeswalker with "0: You gain 1 life." and "{T}: Add {G}."
static WALKER: CardDef = card(
    "Test Walker",
    &[Face::EMPTY
        .types(Types::PLANESWALKER)
        .loyalty(3)
        .abilities(&[
            Ability::loyalty(0).effect(&gain_life(you(), 1)),
            Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Green)),
        ])],
);

/// {0}: "Destroy target permanent that was activated this turn."
static SHORT: CardDef = card(
    "Test Short",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::ActivatedThisTurn)])
            .effect(&destroy(target()))])],
);

/// {G}: "You gain 1 life."
static BLOOM: CardDef = card(
    "Test Bloom",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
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

static CARDS: CardTable =
    CardTable::new(&[&LAND, &WEREWOLF, &MODAL, &WALKER, &SHORT, &BLOOM, &COPIER]);
const DECK: &Decklist = &[
    (26, "Test Land"),
    (3, "Test Werewolf"),
    (3, "Test Modal"),
    (2, "Test Walker"),
    (2, "Test Short"),
    (2, "Test Bloom"),
    (2, "Test Copier"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn is(g: &Game, filter: Filter, slot: Slot) -> bool {
    filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

fn turn_over(g: &mut Game, slot: Slot) {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    g.s.transform_permanent(&g.t, permanent, FaceIx::BACK);
    g.current();
}

#[test]
fn both_kinds_of_double_faced_card_are_double_faced_in_every_zone() {
    let mut g = game();
    for zone in [Zone::Hand, Zone::Graveyard, Zone::Battlefield] {
        for name in [WEREWOLF.name, MODAL.name] {
            let slot = g.give(g.me, name, zone);
            assert!(is(&g, Filter::DoubleFaced, slot), "{name} {zone:?}");
            assert!(!is(&g, Filter::Transformed, slot), "{name} {zone:?}");
        }
    }
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(!is(&g, Filter::DoubleFaced, land));
}

/// See CR 701.27h, and the rulings of the cards that ask: a modal double-faced permanent is never
/// transformed.
#[test]
fn only_a_nonmodal_permanent_with_its_back_face_up_is_transformed() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let modal = g.give(g.me, MODAL.name, Zone::Battlefield);
    turn_over(&mut g, wolf);
    turn_over(&mut g, modal);
    assert!(is(&g, Filter::Transformed, wolf));
    assert!(!is(&g, Filter::Transformed, modal));
}

/// See CR 707.8a: a token copy of a double-faced permanent is double-faced and has the same face up.
#[test]
fn a_token_copy_of_a_transformed_permanent_is_transformed() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    turn_over(&mut g, wolf);
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier));
    g.pass_both();
    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.object(slot).is_token())
        .expect("a token");
    assert!(is(&g, Filter::DoubleFaced, token));
    assert!(is(&g, Filter::Transformed, token));
}

/// The loyalty ability of a Test Walker.
fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// The ruling: "A planeswalker was 'activated' during a turn if one of its abilities was activated
/// that turn. This includes its loyalty abilities and any other activated abilities it may have."
#[test]
fn a_planeswalker_is_activated_by_any_ability_until_the_turn_ends() {
    for for_mana in [false, true] {
        let mut g = game();
        let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
        let other = g.give(g.me, WALKER.name, Zone::Battlefield);
        let short = g.give(g.me, SHORT.name, Zone::Hand);
        g.main(g.me);
        assert!(!g.offers_cast(short), "nothing was activated yet");
        // With no land on the battlefield, the untapped Walker pays for the spell.
        if for_mana {
            let bloom = g.give(g.me, BLOOM.name, Zone::Hand);
            g.s.board().set_tapped(other, true);
            g.pick(cast(bloom));
        } else {
            g.pick(activate(walker));
        }
        assert!(is(&g, Filter::ActivatedThisTurn, walker), "{for_mana}");
        assert!(!is(&g, Filter::ActivatedThisTurn, other));
        assert!(g.offers_cast(short));
        g.s.begin_turn(&g.t).unwrap();
        assert!(!is(&g, Filter::ActivatedThisTurn, walker), "a turn later");
    }
}

/// A double-faced source whose front replaces lethal life loss. The other player
/// controls the original, so only the copy can save its controller.
fn copy_replacement(double_faced: bool) -> (Game, Slot) {
    use vellum_card::{Replaced, Replacement, Rewrite};
    static SAVER: CardDef = card_with_shape(
        "Test Saver",
        Shape::Transforming,
        &[
            bear("Test Saver")
                .for_shape(Shape::Transforming, FaceIx::FRONT)
                .abilities(&[Ability::replacing(&Replacement {
                    replaces: Replaced::LifeReducedToZeroOrLess,
                    rewrite: Rewrite::TransformAndSetLifeOrLose(3),
                })]),
            bear("Test Saved").for_shape(Shape::Transforming, FaceIx::BACK),
        ],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &WEREWOLF, &SAVER]);
    let deck: &Decklist = &[(34, "Test Land"), (3, "Test Werewolf"), (3, "Test Saver")];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let source = g.give(g.them, SAVER.name, Zone::Battlefield);
    let name = if double_faced {
        WEREWOLF.name
    } else {
        LAND.name
    };
    let copy = g.give(g.me, name, Zone::Battlefield);
    let values = g.s.copiable(source);
    let permanent = g.s.permanent_at(copy).unwrap();
    let card = g.s.card_really_is(copy);
    g.s.become_copy(
        &g.t,
        card,
        permanent,
        values,
        crate::facade::state::Duration::EndOfTurn,
    )
    .unwrap();
    g.current();
    (g, copy)
}

fn lethal_loss(g: &mut Game) {
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::game::life::lose(&mut game, g.me, 20).unwrap();
    assert_eq!(g.s.player(g.me).life(), 3);
}

#[test]
fn a_double_faced_copy_turns_over_but_keeps_the_replacement() {
    let (mut g, copy) = copy_replacement(true);
    for _ in 0..2 {
        lethal_loss(&mut g);
        assert_eq!(g.s.object(copy).face(), FaceIx::FRONT);
        assert!(g.s.outcome().is_none());
    }
}

#[test]
fn a_single_faced_copy_fails_to_transform_and_loses_after_setting_life() {
    let (mut g, _) = copy_replacement(false);
    lethal_loss(&mut g);
    assert!(g.s.outcome().is_some());
}
