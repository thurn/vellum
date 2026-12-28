//! "If you've scried this turn": what sets the flag, and the static ability that reads it.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use super::effects::resolve;
use crate::facade::state::{TurnFlag, Zone};
use crate::facade::{CardTable, Profile};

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
