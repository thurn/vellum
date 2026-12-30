//! "Until your next turn, ... each creature you control enters with an additional +1/+1 counter on
//! it" ([CR 614.1d]), an effect that a resolved spell started, with test-only cards.
//!
//! [CR 614.1d]: https://yawgatog.com/resources/magic-rules/#R6141d

mod and_ability;

use vellum_card::effect::build::{add_counters, permanents, replace_until};
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{
    Ability, Amount, CardDef, CounterKind, Duration, Face, Replacement, Rewrite, Types, card, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use super::events::advance_to;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decklist, Profile};

/// {0} instant: "Until your next turn, each creature you control enters with an additional +1/+1
/// counter on it."
static HOPE: CardDef = card(
    "Test Hope",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&replace_until(
            &Replacement::others_enter_with_counters(
                &creature_you_control(),
                CounterKind::PlusOne,
                &Amount::Fixed(1),
            ),
            Duration::UntilYourNextTurn,
        ))])],
);

/// {0} instant: "Put a +1/+1 counter on each creature you control."
static GROW: CardDef = card(
    "Test Grow",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            1,
        ))])],
);

/// "If one or more +1/+1 counters would be put on a creature you control, twice that many are put
/// on it instead."
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::counters_put(
            &creature_you_control(),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Multiply(2),
        ))])],
);

/// A {0} creature with flash.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(vellum_card::Keywords::FLASH)],
);

static CARDS: CardTable = CardTable::new(&[&HOPE, &GROW, &DOUBLER, &BEAR, &LAND]);

const DECK: &Decklist = &[
    (4, HOPE.name),
    (4, GROW.name),
    (2, DOUBLER.name),
    (8, BEAR.name),
    (20, LAND.name),
];

/// Casts a card named `name` for `player`, who has priority, and resolves it.
fn resolves(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

fn plus_one(g: &Game, slot: Slot) -> i64 {
    i64::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

/// A creature that would enter with no counters enters with one for each such effect. One that was
/// there gets none, and counters put on a creature later are not added to.
#[test]
fn each_effect_adds_a_counter_as_a_creature_enters_and_none_later() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let earlier = resolves(&mut g, me, BEAR.name);
    resolves(&mut g, me, HOPE.name);
    let one = resolves(&mut g, me, BEAR.name);
    resolves(&mut g, me, HOPE.name);
    let two = resolves(&mut g, me, BEAR.name);
    assert_eq!(
        [earlier, one, two].map(|slot| plus_one(&g, slot)),
        [0, 1, 2]
    );
    resolves(&mut g, me, GROW.name);
    assert_eq!(
        [earlier, one, two].map(|slot| plus_one(&g, slot)),
        [1, 2, 3]
    );
}

/// The counters it enters with are counters being put on it (see CR 122.6), so they are doubled.
#[test]
fn the_counters_are_themselves_replaced() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, DOUBLER.name, Zone::Battlefield);
    resolves(&mut g, me, HOPE.name);
    let bear = resolves(&mut g, me, BEAR.name);
    assert_eq!(plus_one(&g, bear), 2);
}

/// It is of the creatures the player who cast it controls, for the opponent's turn too, and ends as
/// that player's next turn begins.
#[test]
fn the_effect_is_its_controllers_and_ends_with_their_next_turn() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    resolves(&mut g, me, HOPE.name);
    advance_to(&g.t, &mut g.s, &mut g.x, them, TurnStep::PrecombatMain);
    let theirs = resolves(&mut g, them, BEAR.name);
    assert_eq!(plus_one(&g, theirs), 0);
    assert!(g.s.has_lasting_replacements());
    advance_to(&g.t, &mut g.s, &mut g.x, me, TurnStep::PrecombatMain);
    assert!(!g.s.has_lasting_replacements());
    let mine = resolves(&mut g, me, BEAR.name);
    assert_eq!(plus_one(&g, mine), 0);
}
