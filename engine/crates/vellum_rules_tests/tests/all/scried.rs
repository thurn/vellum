//! "If you've scried this turn": what sets the flag, and the static ability that reads it.

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use super::effects::resolve;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnFlag, Zone, ZoneKey};
use crate::facade::zone::Place as At;
use crate::facade::{CardTable, Opt, Profile};

static SCRY_ONE: Ability = Ability::activated(Cost::NONE).effect(&scry(you(), 1));
static SCRY_ZERO: Ability = Ability::activated(Cost::NONE).effect(&scry(you(), 0));

/// "As long as you've scried or surveilled this turn, this creature has deathtouch."
static WATCHER: CardDef = Face::EMPTY
    .named("Test Watcher")
    .types(Types::CREATURE)
    .power_toughness(2, 3)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(vellum_card::phrases::you_scried_or_surveilled()),
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
static CARDS: CardTable = CardTable::new(&[&LAND, &WATCHER]);

/// See CR 701.22b: "If a player is instructed to scry 0, no scry event occurs." A scry counts for
/// the player who scried alone, until the turn ends.
#[test]
fn a_scry_counts_for_its_player_until_the_turn_ends() {
    let mut game = Game::with(
        &CARDS,
        &[(36, LAND.name), (4, WATCHER.name)],
        Profile::EXACT,
    );
    let (me, them) = (game.me, game.them);
    let watcher = game.give(me, WATCHER.name, Zone::Battlefield);
    let theirs = game.give(them, WATCHER.name, Zone::Battlefield);
    let source = game.s.object_ref(watcher);
    let mut scratch = crate::facade::Scratch::new();
    let mut scries = |game: &mut Game, ability| {
        resolve(
            &game.t,
            &mut game.s,
            &mut scratch,
            source,
            ability,
            &[],
            &[0],
        );
        game.current();
        let has = |slot| (game.s.keywords(&game.t, slot)).contains(Keywords::DEATHTOUCH);
        (has(watcher), has(theirs))
    };
    assert_eq!(scries(&mut game, &SCRY_ZERO), (false, false));
    assert!(!game.s.turn_flagged(TurnFlag::Scried, me));
    assert_eq!(scries(&mut game, &SCRY_ONE), (true, false));
    assert!(game.s.turn_flagged(TurnFlag::Scried, me));

    game.s.begin_turn(&game.t).unwrap();
    game.current();
    assert!(!game.s.turn_flagged(TurnFlag::Scried, me));
    assert!(!(game.s.keywords(&game.t, watcher)).contains(Keywords::DEATHTOUCH));
}

/// "If you would scry a number of cards, scry that many cards plus one instead."
static MORE: CardDef = Face::EMPTY
    .named("Test Farsight")
    .types(Types::ENCHANTMENT)
    .abilities(&[Ability::replacing(&Replacement::scries_plus(
        Players::You,
        1,
    ))])
    .card();
static MORE_CARDS: CardTable = CardTable::new(&[&LAND, &MORE, &WATCHER]);

/// Each of two such effects applies once ([CR 614.5]): "A replacement effect doesn’t invoke itself
/// repeatedly; it gets only one opportunity to affect an event". A scry of 0 is no event, and an
/// opponent's scry isn't theirs to change.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[test]
fn each_of_two_effects_adds_its_card_to_a_scry_once() {
    let mut game = Game::with(
        &MORE_CARDS,
        // The game keeps the flag of a scry only for a card that reads it.
        &[(32, LAND.name), (4, MORE.name), (4, WATCHER.name)],
        Profile::EXACT,
    );
    let (me, them) = (game.me, game.them);
    let mine = [(); 2].map(|()| game.give(me, MORE.name, Zone::Battlefield));
    let theirs = game.give(them, LAND.name, Zone::Battlefield);
    let mut scratch = crate::facade::Scratch::new();
    let mut asked = |game: &mut Game, slot, ability| {
        let source = game.s.object_ref(slot);
        // The question of a scry names how many cards it looks at.
        resolve(
            &game.t,
            &mut game.s,
            &mut scratch,
            source,
            ability,
            &[],
            &[],
        )
        .map(|question| question.prompt.count)
    };
    assert_eq!(asked(&mut game, mine[0], &SCRY_ONE), Some(3));
    assert_eq!(asked(&mut game, theirs, &SCRY_ONE), Some(1));
    assert_eq!(asked(&mut game, mine[0], &SCRY_ZERO), None);

    // An empty library gives nothing to look at, and the scry still happens (see CR 701.22d).
    for slot in game.s.library(me).to_vec() {
        (game.s)
            .move_object(&mut Sink::off(), slot, Zone::Graveyard, At::Top)
            .unwrap();
    }
    assert_eq!(asked(&mut game, mine[0], &SCRY_ONE), None);
    assert!(game.s.turn_flagged(TurnFlag::Scried, me));
}

/// "If you would scry a number of cards, draw that many cards instead."
static DRAWS: CardDef = Face::EMPTY
    .named("Test Augur")
    .types(Types::ENCHANTMENT)
    .abilities(&[Ability::replacing(&Replacement::draws_instead_of_scrying(
        Players::You,
    ))])
    .card();
static SCRY_TWO: Ability = Ability::activated(Cost::NONE).effect(&scry(you(), 2));
static SEER: CardDef = Face::EMPTY
    .named("Test Seer")
    .types(Types::ARTIFACT)
    .abilities(&[Ability::activated(Cost::NONE).effect(&scry(you(), 2))])
    .card();
static DRAW_CARDS: CardTable = CardTable::new(&[&LAND, &DRAWS, &MORE, &WATCHER, &SEER]);

/// The draws replace the whole scry (see CR 614.6), so no scry is counted, and a scry of 0 is no
/// event to replace (see CR 701.22b). With an effect that adds a card, the player scrying orders
/// the two (see CR 616.1).
#[test]
fn drawing_replaces_a_scry_and_is_ordered_with_an_effect_that_adds_to_it() {
    let mut game = Game::with(
        &DRAW_CARDS,
        &[(32, LAND.name), (4, DRAWS.name), (4, WATCHER.name)],
        Profile::EXACT,
    );
    let me = game.me;
    let augur = game.give(me, DRAWS.name, Zone::Battlefield);
    let mut scratch = crate::facade::Scratch::new();
    let mut scries = |game: &mut Game, ability| {
        let source = game.s.object_ref(augur);
        let before = game.s.zone(ZoneKey::Of(me, Zone::Hand)).count();
        let question = resolve(
            &game.t,
            &mut game.s,
            &mut scratch,
            source,
            ability,
            &[],
            &[],
        );
        assert!(question.is_none(), "{question:?}");
        game.s.zone(ZoneKey::Of(me, Zone::Hand)).count() - before
    };
    assert_eq!(scries(&mut game, &SCRY_ZERO), 0);
    assert_eq!(scries(&mut game, &SCRY_TWO), 2);
    assert!(!game.s.turn_flagged(TurnFlag::Scried, me));
}

#[test]
fn the_player_scrying_chooses_whether_a_card_is_added_before_drawing() {
    let mut game = Game::with(
        &DRAW_CARDS,
        &[
            (32, LAND.name),
            (2, DRAWS.name),
            (2, MORE.name),
            (2, SEER.name),
            (2, WATCHER.name),
        ],
        Profile::EXACT,
    );
    let me = game.me;
    game.give(me, DRAWS.name, Zone::Battlefield);
    let more = game.give(me, MORE.name, Zone::Battlefield);
    let seer = game.give(me, SEER.name, Zone::Battlefield);
    let before = game.s.zone(ZoneKey::Of(me, Zone::Hand)).count();
    game.pick(Opt::Activate {
        slot: seer,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
    let question = game.current();
    assert_eq!(question.len(), 2, "which applies first: {question:?}");
    game.pick(Opt::Object(more));
    let drawn = game.s.zone(ZoneKey::Of(me, Zone::Hand)).count() - before;
    assert_eq!(drawn, 3, "one more card, then the draws");
}
