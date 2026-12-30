//! The intervening "if" of a delayed triggered ability that waits for a step ([CR 603.4]): "When the
//! trigger event occurs, the ability checks whether the stated condition is true. The ability
//! triggers only if it is; otherwise it does nothing."
//!
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Profile};

/// "At the beginning of the next end step, if you control an artifact, you gain 5 life."
static WAITER: CardDef = card(
    "Test Waiter",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::NONE)
        .abilities(&[
            Ability::spell().effect(&delay(1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .only_if(&exists(&permanents_controlled_by(
                    &Players::You,
                    Filter::Types(Types::ARTIFACT),
                )))
                .effect(&gain_life(you(), 5)),
        ])],
);
static ROCK: CardDef = card("Test Rock", &[Face::EMPTY.types(Types::ARTIFACT)]);

/// "{0}: You gain 1 life", which nobody activates: it has its controller asked at every priority.
static BELL: CardDef = card(
    "Test Bell",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WAITER, &ROCK, &BELL]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (5, WAITER.name),
    (3, ROCK.name),
    (2, BELL.name),
];

/// A game in which the ability waits for the end step of the turn it is.
fn waiting() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Hand);
    }
    g.give(g.me, BELL.name, Zone::Battlefield);
    let spell = g.give(g.me, WAITER.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.delayed().len(), 1);
    g
}

/// Passes until the next turn begins, and says whether an ability was ever on the stack.
fn triggered_this_turn(g: &mut Game) -> bool {
    let active = g.s.turn().active();
    let mut triggered = false;
    while g.s.turn().active() == active {
        g.decide();
        triggered |= !g.s.stack().is_empty();
        g.choose(Choice(0));
    }
    triggered
}

#[test]
fn an_ability_whose_condition_holds_goes_on_the_stack() {
    let mut g = waiting();
    g.give(g.me, ROCK.name, Zone::Battlefield);
    assert!(triggered_this_turn(&mut g));
    assert_eq!(g.s.player(g.me).life(), 25);
}

/// It waited for that end step alone, so it does not wait for the next one either (see CR 603.7b).
#[test]
fn an_ability_whose_condition_fails_never_triggers() {
    let mut g = waiting();
    assert!(!triggered_this_turn(&mut g));
    assert_eq!(g.s.delayed().len(), 0);
    g.give(g.me, ROCK.name, Zone::Battlefield);
    assert!(!triggered_this_turn(&mut g));
    assert_eq!(g.s.player(g.me).life(), 20);
}
