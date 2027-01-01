//! A delayed "when that creature dies" ability whose intervening "if" asks about that creature's
//! counters ([CR 603.4]), which are read as it last existed ([CR 608.2h]).
//!
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::effect::build::{delay_with, destroy, gain_life, target, you};
use vellum_card::{
    Condition, Cost, CounterKind, Filter, Objects, Subject, TargetSpec, Trigger, TriggerEvent, card,
};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Opt, Profile};

const DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::Carried(Filter::Any)).next();

/// "{0}: When target creature dies, if it had an egg counter on it, you gain 5 life. When it
/// dies, if it had no counters on it, you gain 1 life."
static NEST: CardDef = card(
    "Test Nest",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&delay_with(1, target())),
        Ability::triggered(&DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                Filter::WithCounter(Some(CounterKind::Egg)),
            ))
            .effect(&gain_life(you(), 5)),
        Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&delay_with(3, target())),
        Ability::triggered(&DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Not(&Filter::WithCounter(None)),
            ))
            .effect(&gain_life(you(), 1)),
    ])],
);

/// "{0}: Destroy target creature."
static AXE: CardDef = card(
    "Test Axe",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &NEST, &AXE]);

fn activate(g: &mut Game, source: Slot, ability: u8, on: Slot) {
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(ability),
    });
    g.pick_object(on);
    g.pass_both();
}

/// The life gained when a Bear with or without an egg counter dies under both delayed abilities.
fn gained(egg: bool) -> i64 {
    let mut g = Game::with(
        &CARDS,
        &[
            (30, "Test Land"),
            (4, "Test Bear"),
            (4, "Test Nest"),
            (4, "Test Axe"),
        ],
        Profile::EXACT,
    );
    let nest = g.give(g.me, "Test Nest", Zone::Battlefield);
    let axe = g.give(g.me, "Test Axe", Zone::Battlefield);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    // A second creature, unlike the first, so that each target is a choice.
    let other = g.give(g.me, "Test Bear", Zone::Battlefield);
    g.s.board()
        .set_counters(other, CounterKind::PlusOne, 1)
        .unwrap();
    if egg {
        g.s.board().set_counters(bear, CounterKind::Egg, 1).unwrap();
    }
    activate(&mut g, nest, 0, bear);
    activate(&mut g, nest, 2, bear);
    assert_eq!(g.s.delayed().len(), 2);
    activate(&mut g, axe, 0, bear);
    loop {
        g.decide();
        if g.s.stack().is_empty() && g.s.triggers().is_empty() {
            break;
        }
        g.choose(Choice(0));
    }
    i64::from(g.s.player(g.me).life()) - 20
}

#[test]
fn the_dead_creatures_counters_are_read_as_the_ability_resolves() {
    assert_eq!(gained(true), 5);
    assert_eq!(gained(false), 1);
}
