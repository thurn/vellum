//! "Do this only once each turn" (`Limit::DoOnceEachTurn`), said after a triggered ability's
//! optional action, and "for each of that spell's colors" (`Amount::ColorsOf`), as Ancient
//! Cornucopia's "Whenever you cast a spell that's one or more colors, you may gain 1 life for
//! each of that spell's colors. Do this only once each turn." CR 603.2h: "This ability
//! triggers only if its source's controller has not yet taken the indicated action that
//! turn."
//!
//! The listener's controller's life shows how many times the action was taken, and how many
//! colors it counted.

use vellum_card::Malformed;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// An instant card of `colors` with no mana cost and `abilities`.
macro_rules! instant {
    ($name:expr, $colors:expr, $abilities:expr $(,)?) => {
        card(
            $name,
            &[Face {
                has_mana_cost: true,
                types: Types::INSTANT,
                colors: $colors,
                abilities: $abilities,
                ..Face::EMPTY
            }],
        )
    };
}

static GAIN: Effect = gain_life(Players::You, 0);
static GAIN_PER_COLOR: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Times(1, &Amount::ColorsOf(Objects::TriggeredOn)),
};
static MAY_GAIN: Effect = may(Players::You, &GAIN_PER_COLOR);

/// "Whenever you cast a spell that's one or more colors, you may gain 1 life for each of that
/// spell's colors. Do this only once each turn."
static CORNUCOPIA: CardDef = card(
    "Test Cornucopia",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::triggered(&const { Trigger::casts(Players::You, Filter::Colored) })
                .effect(&MAY_GAIN)
                .do_only_once_each_turn(),
        ],
        ..Face::EMPTY
    }],
);
static RED: CardDef = instant!(
    "Test Once Red",
    Colors::RED,
    &[Ability::spell().effect(&GAIN)]
);
static RED_GREEN: CardDef = instant!(
    "Test Once Red Green",
    Colors::RED.union(Colors::GREEN),
    &[Ability::spell().effect(&GAIN)]
);
static COLORLESS: CardDef = instant!(
    "Test Once Colorless",
    Colors::NONE,
    &[Ability::spell().effect(&GAIN)]
);
/// "Counter target spell."
static COUNTER: CardDef = instant!(
    "Test Once Counter",
    Colors::NONE,
    &[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))]
);
/// "Whenever you cast a spell that's one or more colors, you may cast a card named Test Once
/// Colorless from your hand without paying its mana cost. Do this only once each turn."
static FREE_CASTER: CardDef = card(
    "Test Free Caster",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::triggered(&const { Trigger::casts(Players::You, Filter::Colored) })
                .effect(
                    &const {
                        may_cast_free(
                            Players::You,
                            cards_in(
                                vellum_card::Zone::Hand,
                                &Players::You,
                                Filter::Named("Test Once Colorless"),
                            ),
                        )
                    },
                )
                .do_only_once_each_turn(),
        ],
        ..Face::EMPTY
    }],
);
/// "Do this only once each turn" with nothing to decline: refused. Built without `card`,
/// whose check would refuse it as it compiles.
static REFUSED: CardDef = CardDef {
    name: "Test Once Refused",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&const { Trigger::casts(Players::You, Filter::Colored) })
                .effect(&GAIN_PER_COLOR)
                .do_only_once_each_turn(),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &CORNUCOPIA,
    &FREE_CASTER,
    &RED,
    &RED_GREEN,
    &COLORLESS,
    &COUNTER,
    &REFUSED,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, CORNUCOPIA.name),
    (1, FREE_CASTER.name),
    (4, RED.name),
    (2, RED_GREEN.name),
    (2, COLORLESS.name),
    (2, COUNTER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// Casts a card of mine from my hand, with priority set to me, at `target` if it asks for one.
fn cast_mine(g: &mut Game, card: &str, target: Option<Slot>) -> Slot {
    let spell = g.give(g.me, card, Zone::Hand);
    g.s.board().set_priority(g.me);
    g.pick(cast(spell));
    if let Some(target) = target
        && g.current().kind != DecisionKind::Priority
    {
        g.pick_object(target);
    }
    spell
}

/// Lets the stack and every waiting trigger resolve, both players passing, answering each
/// "you may" with `yes`, and returns how many times one was asked.
fn resolve(g: &mut Game, yes: bool) -> usize {
    let mut asked = 0;
    for _ in 0..64 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return asked;
        }
        let d = g.current();
        match d.kind {
            DecisionKind::Priority => {
                let pass = index_of(&d, Opt::Pass).expect("a pass");
                g.choose(pass);
            }
            DecisionKind::YesNo => {
                asked += 1;
                g.pick(if yes { Opt::Yes } else { Opt::No });
            }
            _ => panic!("unexpected {d:?}"),
        }
    }
    panic!("the stack never emptied");
}

/// Begins the next turn, with me active in my precombat main phase.
fn next_turn(g: &mut Game) {
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
}

#[test]
fn once_taken_a_second_colored_spell_does_not_trigger() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 1);
    assert_eq!(life(&g), before + 1);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 0, "the action was taken this turn");
    assert_eq!(life(&g), before + 1);
}

#[test]
fn declined_it_triggers_again() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, false), 1);
    assert_eq!(life(&g), before);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 1, "a no takes no action");
    assert_eq!(life(&g), before + 1);
}

#[test]
fn next_turn_it_triggers_again() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED.name, None);
    resolve(&mut g, true);
    next_turn(&mut g);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 1);
    assert_eq!(life(&g), before + 2);
}

#[test]
fn two_copies_each_do_it_once() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 2, "one for each permanent");
    assert_eq!(life(&g), before + 2);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(resolve(&mut g, true), 0);
    assert_eq!(life(&g), before + 2);
}

#[test]
fn a_second_trigger_on_the_stack_is_not_offered_once_the_first_is_taken() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    // Both spells are cast before either trigger resolves, so both trigger.
    cast_mine(&mut g, RED.name, None);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(g.s.stack().len() + g.s.triggers().len(), 4);
    assert_eq!(resolve(&mut g, true), 1, "the second may not do it again");
    assert_eq!(life(&g), before + 1);
}

#[test]
fn a_countered_spells_colors_are_its_last_known_ones() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    let spell = cast_mine(&mut g, RED_GREEN.name, None);
    // The trigger goes on the stack above the spell; the counterspell above both.
    assert_eq!(g.current().kind, DecisionKind::Priority);
    cast_mine(&mut g, COUNTER.name, Some(spell));
    assert_eq!(resolve(&mut g, true), 1);
    assert_eq!(life(&g), before + 2, "red and green, though countered");
}

#[test]
fn a_colorless_spell_does_not_trigger() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, COLORLESS.name, None);
    assert_eq!(resolve(&mut g, true), 0);
    assert_eq!(life(&g), before);
}

#[test]
fn a_two_color_spell_gives_two_life() {
    let mut g = game();
    g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED_GREEN.name, None);
    assert_eq!(resolve(&mut g, true), 1);
    assert_eq!(life(&g), before + 2);
}

#[test]
fn do_once_needs_a_choice() {
    assert_eq!(REFUSED.check(), Err(Malformed::DoOnceWithoutChoice));
    assert_eq!(CORNUCOPIA.check(), Ok(()));
}

/// Casts a red spell of mine and answers the free cast its trigger offers: with a card named in
/// the offer, or with none. Returns whether the cast was offered.
fn offered_cast(g: &mut Game, take: Option<Slot>) -> bool {
    cast_mine(g, RED.name, None);
    let mut offered = false;
    for _ in 0..64 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return offered;
        }
        let d = g.current();
        match (d.kind, take) {
            (DecisionKind::CastOffer, Some(card)) => {
                offered = true;
                g.pick_object(card);
            }
            (DecisionKind::CastOffer, None) => {
                offered = true;
                g.pick(Opt::Done);
            }
            _ => g.pick(Opt::Pass),
        }
    }
    panic!("the stack never emptied");
}

/// CR 603.2h: "This ability triggers only if its source's controller has not yet taken the
/// indicated action that turn." A cast offered and declined is no action taken.
#[test]
fn a_free_cast_is_taken_once_and_declining_it_takes_nothing() {
    let mut g = game();
    g.give(g.me, FREE_CASTER.name, Zone::Battlefield);
    let free = g.give(g.me, COLORLESS.name, Zone::Hand);
    let kept = g.give(g.me, COLORLESS.name, Zone::Hand);
    assert!(offered_cast(&mut g, None));
    assert!(offered_cast(&mut g, Some(free)), "declining took no action");
    assert!(!offered_cast(&mut g, Some(kept)), "the cast was the action");
    assert_eq!(g.s.object(kept).zone(), Zone::Hand);
}
