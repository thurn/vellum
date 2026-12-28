//! Preparation from instructions, and timing for an instant prepare spell.

use vellum_card::definition::{Shape, card_with_shape};
use vellum_card::prelude::*;
use vellum_kernel::filter::Evaluate as _;

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of};
use crate::facade::additions::Addition;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Opt, Profile};

static PREPARATION: CardDef = card_with_shape(
    "Test Preparation",
    Shape::Prepared,
    &[
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .excepts(&[CopyException::RED])
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Face::EMPTY
            .named("Test Instant Inset")
            .cost(ManaCost::generic(1))
            .types(Types::INSTANT)
            .for_shape(Shape::Prepared, FaceIx::BACK)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 1))]),
    ],
);

static PREPARE: CardDef = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .named("Test Prepare")
    .types(Types::SORCERY)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prepare(target()))])
    .card();

static UNPREPARE: CardDef = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .named("Test Unprepare")
    .types(Types::SORCERY)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&unprepare(target()))])
    .card();

/// "Whenever you cast a prepared spell, copy it."
static CODEX: CardDef = Face::EMPTY
    .named("Test Codex")
    .types(Types::ARTIFACT)
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::Prepared) })
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

static CARDS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &PREPARATION, &PREPARE, &UNPREPARE, &CODEX]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (15, LAND.name),
            (1, BEAR.name),
            (1, PREPARATION.name),
            (3, PREPARE.name),
            (2, UNPREPARE.name),
            (1, CODEX.name),
        ],
        Profile::EXACT,
    )
}

#[test]
fn an_instant_prepare_spell_can_be_cast_on_the_opponents_turn() {
    let mut game = game();
    let permanent = game.give(game.me, PREPARATION.name, Zone::Hand);
    let land = game.give(game.me, LAND.name, Zone::Battlefield);
    let priority = game.current();
    assert!(index_of(&priority, cast(permanent)).is_some());
    assert!(
        index_of(
            &priority,
            Opt::Cast {
                slot: permanent,
                face: FaceIx::BACK,
                costs: Castings::NONE,
            }
        )
        .is_none()
    );
    game.pick(cast(permanent));
    game.pass_both();

    let copies = game.s.in_zone(Zone::Exile);
    let copy = super::fixture_slots(copies).next().unwrap();
    assert_eq!(copies.count(), 1);
    assert_eq!(game.s.name(&game.t, copy), "Test Instant Inset");

    game.main(game.them);
    assert!(!game.offers_cast(copy));
    game.choose(crate::facade::Choice(0));
    assert!(game.offers_cast(copy));
    game.pick(Opt::Cast {
        slot: copy,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    });
    assert!(game.s.object(land).is_tapped());
    assert!(!game.s.is_prepared(permanent));
    game.pass_both();
    assert_eq!(game.s.player(game.me).life(), 21);
    game.decide();
    assert_eq!(game.s.object(copy).zone(), Zone::Nowhere);
}

/// See CR 723.3d: "If a prepare spell is copied, the copy is also a prepare spell." The creature
/// spell of the same card is none, and the copy was not cast.
#[test]
fn only_a_prepare_spell_is_a_prepared_spell() {
    let mut game = game();
    game.give(game.me, CODEX.name, Zone::Battlefield);
    game.give(game.me, LAND.name, Zone::Battlefield);
    let permanent = game.give(game.me, PREPARATION.name, Zone::Hand);
    let prepared = |game: &Game, slot| {
        Filter::Prepared.matches(&game.s, &game.t, slot, game.me, &vellum_card::Words::NONE)
    };
    game.pick(cast(permanent));
    assert_eq!(game.s.stack().len(), 1);
    assert!(!prepared(&game, permanent));
    game.pass_both();
    assert!(prepared(&game, permanent));

    let copy = super::fixture_slots(game.s.in_zone(Zone::Exile))
        .next()
        .unwrap();
    assert!(!prepared(&game, copy));
    game.pick(Opt::Cast {
        slot: copy,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    });
    assert!(!prepared(&game, permanent));
    assert!(prepared(&game, copy));
    assert_eq!(game.s.stack().len(), 2);
    game.pass_both();
    // The copy resolves first, and nothing copies it in turn.
    let spells = super::fixture_slots(game.s.in_zone(Zone::Stack));
    assert_eq!(spells.filter(|&slot| prepared(&game, slot)).count(), 2);
    assert_eq!(game.s.stack().len(), 2);
    game.pass_both();
    game.pass_both();
    assert_eq!(game.s.player(game.me).life(), 22);
}

/// "Create two tokens that are copies of target creature. Each creature you control becomes
/// prepared."
static TWINS: CardDef = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .named("Test Twins")
    .types(Types::INSTANT)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            create_copies_arriving(you(), target(), Amount::Fixed(2), None, &Arrival::NONE),
            prepare(permanents(creature_you_control())),
        ]))])
    .card();

/// The same preparation card without "This creature enters prepared."
static UNPREPARED: CardDef = card_with_shape(
    "Test Unprepared",
    Shape::Prepared,
    &[
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::CREATURE)
            .power_toughness(2, 2),
        Face::EMPTY
            .named("Test Sorcery Inset")
            .cost(ManaCost::generic(1))
            .types(Types::SORCERY)
            .for_shape(Shape::Prepared, FaceIx::BACK)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 1))]),
    ],
);

static TWIN_CARDS: CardTable = CardTable::new(&[&LAND, &TWINS, &UNPREPARED]);

/// See CR 723.3c: "its controller creates a copy of that object in exile". Identical tokens may
/// share a slot in a `Large` game, but each of these has a spell of its own.
#[test]
fn each_of_two_identical_tokens_gets_a_prepare_spell() {
    use super::stacks::{
        cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
    };

    let (t, mut s) = large_game_of(
        &TWIN_CARDS,
        &[(52, LAND.name), (4, TWINS.name), (4, UNPREPARED.name)],
    );
    let me = refresh_and_decide(&t, &mut s).player;
    let first = put_token_stack_on_battlefield(&t, &mut s, me, &UNPREPARED, 1);
    cast_the_spell(&t, &mut s, TWINS.name, first);
    let prepared = s.battlefield().iter().filter(|&&slot| s.is_prepared(slot));
    assert_eq!(prepared.count(), 3);
    assert_eq!(s.in_zone(Zone::Exile).count(), 3);
}

#[test]
fn preparing_and_unpreparing_only_changes_a_designation_once() {
    let mut game = game();
    let permanent = game.give(game.me, PREPARATION.name, Zone::Hand);
    let bear = game.give(game.me, BEAR.name, Zone::Battlefield);
    let prepare_normal = game.give(game.me, PREPARE.name, Zone::Hand);

    game.pick(cast(prepare_normal));
    game.pass_both();
    assert!(!game.s.is_prepared(bear));
    assert!(game.s.in_zone(Zone::Exile).is_empty());

    game.pick(cast(permanent));
    game.pass_both();
    let copy = super::fixture_slots(game.s.in_zone(Zone::Exile))
        .next()
        .unwrap();
    let first = game.s.object_ref(copy);

    let prepare_again = game.give(game.me, PREPARE.name, Zone::Hand);
    game.pick(cast(prepare_again));
    game.pick_object(permanent);
    game.pass_both();
    assert!(game.s.is_current(first));
    assert_eq!(game.s.in_zone(Zone::Exile).count(), 1);

    for _ in 0..2 {
        let instruction = game.give(game.me, UNPREPARE.name, Zone::Hand);
        game.pick(cast(instruction));
        game.pick_object(permanent);
        game.pass_both();
        assert!(!game.s.is_prepared(permanent));
        assert!(!game.s.is_current(first));
        assert!(game.s.in_zone(Zone::Exile).is_empty());
    }

    let prepare_after = game.give(game.me, PREPARE.name, Zone::Hand);
    game.pick(cast(prepare_after));
    game.pick_object(permanent);
    game.pass_both();
    assert!(game.s.is_prepared(permanent));
    assert_eq!(game.s.in_zone(Zone::Exile).count(), 1);
}

#[test]
fn becoming_a_copy_keeps_the_prepare_spell_without_the_designation() {
    let mut game = game();
    let original = game.give(game.me, PREPARATION.name, Zone::Hand);
    let bear = game.give(game.me, BEAR.name, Zone::Battlefield);
    game.pick(cast(original));
    game.pass_both();

    let preparation = game.s.copiable(original);
    let source = preparation.record(&game.t).0;
    let red = Addition::new(source, FaceIx::FRONT, ExceptIx::new(0));
    let preparation = preparation.with_addition(red).unwrap();
    let bear_permanent = game.s.permanent_at(bear).unwrap();
    game.s
        .become_copy(
            &game.t,
            source,
            bear_permanent,
            preparation,
            crate::facade::state::Duration::Indefinite,
        )
        .unwrap();
    assert_eq!(game.s.copiable(bear).colors(&game.t), Colors::RED);
    assert!(!game.s.is_prepared(bear));
    assert_eq!(game.s.in_zone(Zone::Exile).count(), 1);

    let instruction = game.give(game.me, PREPARE.name, Zone::Hand);
    game.pick(cast(instruction));
    game.pick_object(bear);
    game.pass_both();
    assert!(game.s.is_prepared(bear));
    let copies = game.s.in_zone(Zone::Exile);
    assert_eq!(copies.count(), 2);
    for copy in super::fixture_slots(copies) {
        assert_eq!(game.s.copiable(copy).colors(&game.t), Colors::NONE);
    }
}
