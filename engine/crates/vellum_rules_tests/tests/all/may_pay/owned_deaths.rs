//! "Whenever another creature you own dies, return it to your hand unless target opponent pays
//! 3 life": whose creature triggers it, who is asked, and what a short or exact life total and a
//! card gone from the graveyard change (CR 108.3, CR 118.3, CR 118.12a, CR 603.10a).
//!
//! Implements: none. Exercises `another_owned_creature_dies` with a payment of life.

use vellum_card::effect::build::{
    destroy, permanents, return_to_hand, target, target_player, unless,
};
use vellum_card::prelude::another_owned_creature_dies;
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Face, ObjectAbility, Objects, Purpose, TargetSpec, Types,
};

use crate::LAND;
use crate::cast::Game;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Step, next};

/// A 5/4 creature with the trigger, "{0}: Destroy target creature." and "{0}: Destroy all
/// creatures."
static KEEPER: CardDef = vellum_card::definition::card(
    "Test Keeper",
    &[Face {
        types: Types::CREATURE,
        power: Some(5),
        toughness: Some(4),
        abilities: &[
            Ability::triggered(&another_owned_creature_dies())
                .target(&TargetSpec::opponent())
                .effect(&unless(
                    &return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
                    target_player(),
                    Cost::part(&CostPart::Life(3)),
                )),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
            Ability::activated(Cost::NONE)
                .effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &KEEPER, &BEAR]);
const DECK: &Decklist = &[(30, LAND.name), (1, KEEPER.name), (4, BEAR.name)];

struct Board {
    game: Game,
    keeper: Slot,
    bear: Slot,
}

/// The keeper on the starting player's battlefield, a bear that `owner` owns and `controller`
/// controls (each is whether it is the starting player), and the other player at `life`.
fn board(owner: bool, controller: bool, life: i16) -> Board {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let seat = |game: &Game, mine: bool| if mine { game.me } else { game.them };
    let keeper = game.give(game.me, KEEPER.name, Zone::Battlefield);
    let bear = game.give(seat(&game, owner), BEAR.name, Zone::Battlefield);
    let (controller, them): (Seat, Seat) = (seat(&game, controller), game.them);
    game.s.board().set_controller(bear, controller);
    game.s.board().set_life(them, life);
    crate::facade::rederive(&mut game.s, &game.t).unwrap();
    Board { game, keeper, bear }
}

/// Activates "Destroy target creature" at the bear and lets it resolve.
fn destroy_bear(b: &mut Board) {
    let slot = b.keeper;
    b.game.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(1),
    });
    b.game.pick_object(b.bear);
    b.game.pass_both();
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Graveyard);
    b.game.current();
}

fn their_life(b: &Board) -> i16 {
    b.game.s.player(b.game.them).life()
}

#[test]
fn an_owned_creature_an_opponent_controlled_returns_when_they_decline() {
    let mut b = board(true, false, 20);
    destroy_bear(&mut b);
    b.game.pass_both();
    let d = b.game.current();
    assert_eq!((d.kind, d.player), (DecisionKind::YesNo, b.game.them));
    assert_eq!(d.prompt.purpose, Purpose::UnlessPaysLife);
    b.game.pick(Opt::No);
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Hand);
    assert_eq!(their_life(&b), 20);
}

#[test]
fn a_borrowed_creature_its_controller_does_not_own_triggers_nothing() {
    let mut b = board(false, true, 20);
    destroy_bear(&mut b);
    assert!(b.game.s.stack().is_empty());
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Graveyard);
}

/// A player with 2 life can't pay 3 (CR 118.3), so the card returns with no question.
#[test]
fn an_opponent_short_of_the_life_is_not_asked() {
    let mut b = board(true, true, 2);
    destroy_bear(&mut b);
    b.game.pass_both();
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Hand);
    assert_eq!(their_life(&b), 2);
}

/// A player with exactly 3 life may pay it all (CR 119.4), and then loses at 0 life.
#[test]
fn an_opponent_at_exactly_the_life_may_pay_and_loses() {
    let mut b = board(true, true, 3);
    destroy_bear(&mut b);
    b.game.pass_both();
    assert_eq!(b.game.current().kind, DecisionKind::YesNo);
    b.game.pick(Opt::Yes);
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Graveyard);
    let me = b.game.me;
    let g = &mut b.game;
    let step = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(matches!(step, Step::Over(Outcome::Win(winner)) if winner == me));
}

/// The source sees a creature that dies at the same time as itself (CR 603.10a), and its own
/// death is not another creature's.
#[test]
fn a_source_that_dies_too_triggers_for_the_other_creature_alone() {
    let mut b = board(true, true, 20);
    let slot = b.keeper;
    b.game.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(2),
    });
    b.game.pass_both();
    b.game.current();
    assert_eq!(b.game.s.object(b.keeper).zone(), Zone::Graveyard);
    assert_eq!(b.game.s.stack().len(), 1);
    b.game.pass_both();
    b.game.pick(Opt::No);
    assert_eq!(b.game.s.object(b.bear).zone(), Zone::Hand);
    assert_eq!(b.game.s.object(b.keeper).zone(), Zone::Graveyard);
}
