//! A delayed triggered ability that says "when this creature leaves the battlefield this turn,
//! sacrifice that creature": it watches its own source and carries the other object, lasts for the
//! turn (see CR 603.7b), and finds only what its controller still controls (see CR 701.21a).

use vellum_card::effect::build::{
    carried_objects_you_control, delay_with, destroy, sacrifice, sequence, target, this,
};
use vellum_card::{Cost, Duration, Filter, Subject, TargetSpec, Trigger, TriggerEvent, card};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Opt, Profile};

/// "{T}: Choose target creature. When this creature leaves the battlefield this turn, sacrifice
/// that creature. When that creature leaves the battlefield this turn, sacrifice this creature."
static MOUNT: CardDef = card(
    "Test Mount",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
    .abilities(&[
        Ability::activated(Cost::TAP)
            .targeting(&[TargetSpec::creature()])
            .effect(&sequence(&[
                delay_with(1, target()),
                delay_with(2, target()),
            ])),
        Ability::triggered(&Trigger::LEAVES.until(Duration::EndOfTurn))
            .effect(&sacrifice(carried_objects_you_control())),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Leaves, Subject::Carried(Filter::Any))
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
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

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &MOUNT, &AXE]);

/// A game in which the Mount's ability has resolved, carrying the Bear.
fn marked() -> (Game, Slot, Slot, Slot) {
    let mut g = Game::with(
        &CARDS,
        &[
            (30, "Test Land"),
            (4, "Test Bear"),
            (4, "Test Mount"),
            (4, "Test Axe"),
        ],
        Profile::EXACT,
    );
    let mount = g.give(g.me, "Test Mount", Zone::Battlefield);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    let axe = g.give(g.me, "Test Axe", Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: mount,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(bear);
    g.pass_both();
    assert_eq!(g.s.delayed().len(), 2);
    (g, mount, bear, axe)
}

/// Destroys `creature` and resolves whatever that triggers.
fn kill(g: &mut Game, axe: Slot, creature: Slot) {
    g.pick(Opt::Activate {
        slot: axe,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(creature);
    g.pass_both();
    if !g.s.stack().is_empty() {
        g.pass_both();
    }
}

#[test]
fn the_source_leaving_sacrifices_the_carried_creature_you_still_control() {
    for stolen in [false, true] {
        let (mut g, mount, bear, axe) = marked();
        if stolen {
            let them = g.them;
            g.s.board().set_controller(bear, them);
        }
        kill(&mut g, axe, mount);
        let zone = if stolen {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(g.s.object(bear).zone(), zone, "stolen: {stolen}");
    }
}

#[test]
fn the_carried_creature_leaving_sacrifices_the_source() {
    let (mut g, mount, bear, axe) = marked();
    kill(&mut g, axe, bear);
    assert_eq!(g.s.object(mount).zone(), Zone::Graveyard);
}

#[test]
fn it_ends_with_the_turn() {
    let (mut g, mount, bear, axe) = marked();
    let me = g.me;
    while g.s.turn().active() == me {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.delayed().len(), 0);
    g.decide();
    kill(&mut g, axe, mount);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}
