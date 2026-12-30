//! "Starting with you, each player chooses up to N permanents they control. All permanents other
//! than this that weren't chosen this way phase out." The choices are public, made in turn order
//! ([CR 101.4]), and nothing phases out before the last.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use vellum_card::effect::build::{phase_out_unchosen, this};
use vellum_card::{Ability, CardDef, Cost, Face, ObjectAbility, Purpose, Types};

use super::LAND;
use super::cast::Game;
use crate::facade::replacement::event::{Event, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Opt, Profile, Scratch, paused_events};

static KEEPER: CardDef = vellum_card::definition::card(
    "Test Keeper",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&phase_out_unchosen(2, this()))])],
);
static RELIC: CardDef = vellum_card::definition::card(
    "Test Relic",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &KEEPER, &RELIC]);
    let deck = &[(32, LAND.name), (4, KEEPER.name), (4, RELIC.name)];
    Game::with(&CARDS, deck, Profile::EXACT)
}

#[test]
fn each_player_sees_the_choices_before_theirs_and_the_rest_phase_out_together() {
    let mut game = game();
    game.x = Scratch::recording();
    let (me, them) = (game.me, game.them);
    let keeper = game.give(me, KEEPER.name, Zone::Battlefield);
    let mine = [RELIC.name, LAND.name].map(|name| game.give(me, name, Zone::Battlefield));
    let theirs =
        [RELIC.name, KEEPER.name, LAND.name].map(|name| game.give(them, name, Zone::Battlefield));
    game.pick(Opt::Activate {
        slot: keeper,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();

    let first = game.current();
    assert_eq!(
        (first.player, first.prompt.purpose),
        (me, Purpose::KeepUpTo)
    );
    assert_eq!((first.prompt.count, first.prompt.most), (2, 2));
    game.pick(Opt::Object(mine[0]));
    game.pick(Opt::Done);

    // The opponent is asked with the first player's choice already told, and everything there.
    let second = game.current();
    assert_eq!(second.player, them);
    assert!(game.s.phased_out().is_empty());
    let told: Vec<_> = paused_events(&game.s, &game.t, &mut game.x)
        .into_iter()
        .filter_map(|tagged| match tagged.event {
            Event::PermanentAffected {
                object, controller, ..
            } => Some((object.slot, controller)),
            _ => None,
        })
        .collect();
    assert_eq!(told, [(mine[0], me)]);
    game.pick(Opt::Object(theirs[0]));
    game.pick(Opt::Object(theirs[1]));

    let out = game.s.phased_out();
    for slot in [keeper, mine[0], theirs[0], theirs[1]] {
        assert!(!out.contains(slot));
    }
    assert!(out.contains(mine[1]) && out.contains(theirs[2]));
    assert_eq!(game.current().kind, DecisionKind::Priority);
}

/// A source that has left is not among the permanents, and everything unchosen still phases out.
#[test]
fn a_source_that_left_doesnt_stop_the_rest_from_phasing_out() {
    let mut game = game();
    let (me, them) = (game.me, game.them);
    let keeper = game.give(me, KEEPER.name, Zone::Battlefield);
    let relic = game.give(them, RELIC.name, Zone::Battlefield);
    game.pick(Opt::Activate {
        slot: keeper,
        ability: ObjectAbility::own(0),
    });
    (game.s)
        .move_object(&mut Sink::off(), keeper, Zone::Graveyard, Place::Top)
        .unwrap();
    game.pass_both();
    assert_eq!(game.current().player, them);
    game.pick(Opt::Done);
    assert!(game.s.phased_out().contains(relic));
}
