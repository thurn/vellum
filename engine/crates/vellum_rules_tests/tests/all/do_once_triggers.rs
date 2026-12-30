//! "Do this only once each turn" (`Limit::DoOnceEachTurn`), said after a triggered ability's
//! optional action, and "for each of that spell's colors" (`Amount::ColorsOf`), as Ancient
//! Cornucopia's "Whenever you cast a spell that's one or more colors, you may gain 1 life for
//! each of that spell's colors. Do this only once each turn." CR 603.2h: "This ability
//! triggers only if its source's controller has not yet taken the indicated action that
//! turn."
//!
//! The listener's controller's life shows how many times the action was taken, and how many
//! colors it counted.

use vellum_card::prelude::*;
use vellum_card::{Malformed, PutOnto, Subject};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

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
/// "Whenever you cast a spell that's one or more colors, you may cast a colorless spell from
/// your hand without paying its mana cost. Do this only once each turn."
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
                            cards_in(vellum_card::Zone::Hand, &Players::You, Filter::Colorless),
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

/// "Whenever one or more creatures you control die, you may return one of them to the battlefield
/// tapped under its owner's control. Do this only once each turn."
static BATCH_DIES_RETURNER: CardDef = card(
    "Test Batch Dies Returner",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities:
            &[
                Ability::triggered(
                    &const {
                        Trigger::of(TriggerEvent::Dies, Subject::A(creature_you_control()))
                            .batched()
                    },
                )
                .do_only_once_each_turn()
                .effect(&sequence(&[
                    may_choose(
                        you(),
                        Objects::Carried,
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        ..onto_battlefield(those())
                    }),
                ])),
            ],
        ..Face::EMPTY
    }],
);
static CREATURE: CardDef = card(
    "Test Once Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static TOKEN: CardDef = card(
    "Test Once Token",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);
static MAKE_TOKEN: CardDef = card(
    "Test Make Once Token",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&create_tokens(Players::You, &TOKEN, 1))],
        ..Face::EMPTY
    }],
)
.creating(&[&TOKEN]);
static DESTROY_TARGET: CardDef = instant!(
    "Test Once Destroy",
    Colors::BLACK,
    &[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))]
);
static DESTROY_ALL: CardDef = instant!(
    "Test Once Wrath",
    Colors::WHITE,
    &[Ability::spell().effect(&destroy(permanents(creature())))]
);
static EXILE_GRAVEYARD_CARD: CardDef = instant!(
    "Test Once Exile GY",
    Colors::WHITE,
    &[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))]
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &CORNUCOPIA,
    &FREE_CASTER,
    &BATCH_DIES_RETURNER,
    &CREATURE,
    &MAKE_TOKEN,
    &DESTROY_TARGET,
    &DESTROY_ALL,
    &EXILE_GRAVEYARD_CARD,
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
    (1, BATCH_DIES_RETURNER.name),
    (4, CREATURE.name),
    (2, MAKE_TOKEN.name),
    (2, DESTROY_TARGET.name),
    (2, DESTROY_ALL.name),
    (2, EXILE_GRAVEYARD_CARD.name),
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

/// The permanent leaves with two of its triggers on the stack: the first is taken, and the second,
/// of the same object, is not offered.
#[test]
fn two_triggers_of_a_permanent_that_left_are_taken_once() {
    let mut g = game();
    let source = g.give(g.me, CORNUCOPIA.name, Zone::Battlefield);
    let before = life(&g);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    cast_mine(&mut g, RED.name, None);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.s.move_object(&mut Sink::off(), source, Zone::Exile, Place::Top)
        .unwrap();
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

/// Casts a red spell of mine and takes or declines the free cast its trigger offers. Returns
/// whether the cast was offered.
fn offered_cast(g: &mut Game, take: bool) -> bool {
    cast_mine(g, RED.name, None);
    let mut offered = false;
    for _ in 0..64 {
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            return offered;
        }
        let d = g.current();
        let pass = index_of(&d, Opt::Pass).expect("a pass");
        if d.kind == DecisionKind::CastOffer {
            offered = true;
            let cast = Choice(1);
            g.choose(if take { cast } else { pass });
        } else {
            g.choose(pass);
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
    let free = [(); 2].map(|()| g.give(g.me, COLORLESS.name, Zone::Hand));
    let in_hand = |g: &Game| {
        free.iter()
            .filter(|&&s| g.s.object(s).zone() == Zone::Hand)
            .count()
    };
    assert!(offered_cast(&mut g, false));
    assert_eq!(in_hand(&g), 2);
    assert!(offered_cast(&mut g, true), "declining took no action");
    assert_eq!(in_hand(&g), 1);
    assert!(!offered_cast(&mut g, true), "the cast was the action");
    assert_eq!(in_hand(&g), 1);
}

/// Only a token dying carries no graveyard card (CR 111.6), so no choice is offered and "do this
/// only once each turn" is not consumed. When two real creatures die together and one is exiled
/// from the graveyard before resolution, only the remaining card is still carried (CR 400.7e).
#[test]
fn batched_dies_tokens_do_not_consume_do_once_and_removed_card_is_not_carried() {
    let mut g = game();
    g.give(g.me, BATCH_DIES_RETURNER.name, Zone::Battlefield);
    cast_mine(&mut g, MAKE_TOKEN.name, None);
    assert_eq!(resolve(&mut g, true), 0);
    cast_mine(&mut g, DESTROY_ALL.name, None);
    assert_eq!(
        resolve(&mut g, true),
        0,
        "a dying token leaves no card in the graveyard to offer"
    );

    let a = g.give(g.me, CREATURE.name, Zone::Battlefield);
    let b = g.give(g.me, CREATURE.name, Zone::Battlefield);
    cast_mine(&mut g, DESTROY_ALL.name, None);
    // Let Wrath resolve so both creatures die and the batched dies trigger goes on the stack.
    for _ in 0..8 {
        if g.s.object(a).zone() == Zone::Graveyard && !g.s.stack().is_empty() {
            break;
        }
        let d = g.current();
        g.choose(index_of(&d, Opt::Pass).expect("a pass"));
    }
    assert_eq!(g.s.object(a).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(b).zone(), Zone::Graveyard);

    // Exile `a` in response before the batched dies trigger resolves.
    cast_mine(&mut g, EXILE_GRAVEYARD_CARD.name, Some(a));
    assert_eq!(resolve(&mut g, true), 1);
    assert_eq!(g.s.object(a).zone(), Zone::Exile);
    assert_eq!(g.s.object(b).zone(), Zone::Battlefield);
    assert!(g.s.object(b).is_tapped());
}

/// Two batched-dies `may_choose` triggers stacked before either resolves: accepting the first
/// consumes "do this only once each turn" so the second offers no choice (CR 603.2h).
#[test]
fn batched_dies_optional_choose_consumes_do_once_for_stacked_triggers() {
    let mut g = game();
    g.give(g.me, BATCH_DIES_RETURNER.name, Zone::Battlefield);
    let a = g.give(g.me, CREATURE.name, Zone::Battlefield);
    let b = g.give(g.me, CREATURE.name, Zone::Battlefield);

    // Destroy `a` so trigger 1 is on the stack, then destroy `b` in response so trigger 2 sits on
    // top of trigger 1.
    cast_mine(&mut g, DESTROY_TARGET.name, Some(a));
    for _ in 0..8 {
        if g.s.object(a).zone() == Zone::Graveyard && !g.s.stack().is_empty() {
            break;
        }
        let d = g.current();
        g.choose(index_of(&d, Opt::Pass).expect("a pass"));
    }
    cast_mine(&mut g, DESTROY_TARGET.name, Some(b));
    assert_eq!(
        resolve(&mut g, true),
        1,
        "accepting the top trigger must suppress the second stacked trigger"
    );
    assert_eq!(g.s.object(b).zone(), Zone::Battlefield);
    assert!(g.s.object(b).is_tapped());
    assert_eq!(g.s.object(a).zone(), Zone::Graveyard);
}
