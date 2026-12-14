//! Crew, saddle and day/night act triggers, with test-only cards: "whenever this creature
//! crews a Vehicle" (CR 702.122b), "whenever this Vehicle becomes crewed" (CR 702.122e),
//! "whenever this creature saddles a Mount or crews a Vehicle" (CR 702.171c), and "whenever
//! day becomes night or night becomes day" (CR 732.1a).
//!
//! Each trigger gains its controller a different amount of life, so a life total counts them.

use vellum_card::prelude::*;
use vellum_kernel::DayNight;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::{ObjectAbility, Subject, SubtypeWords, Subtypes};

/// A 3/3 Vehicle with "Whenever this Vehicle becomes crewed, you gain 100 life." and
/// "Crew 2".
static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Vehicle])),
        power: Some(3),
        toughness: Some(3),
        abilities: &[
            Ability::triggered(&Trigger::BECOMES_CREWED).effect(&gain_life(Players::You, 100)),
            Ability::crew(2),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Veteran Motorist's shape: a 1/1 with "Whenever this creature crews a Vehicle, that Vehicle
/// gets +1/+1 until end of turn."
static PILOT: CardDef = card(
    "Test Pilot",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::crews(Subject::This)).effect(&modify(
                Objects::TriggeredOn,
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 with "Whenever this creature saddles a Mount or crews a Vehicle, you gain 10 life."
static RIDER: CardDef = card(
    "Test Rider",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::saddles_or_crews(Subject::This))
                .effect(&gain_life(Players::You, 10)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 2/2 Mount with "Whenever this creature becomes saddled, you gain 200 life." and
/// "Saddle 1".
static MOUNT: CardDef = card(
    "Test Mount",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::triggered(&Trigger::BECOMES_SADDLED).effect(&gain_life(Players::You, 200)),
            Ability::saddle(1),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An artifact whose ability costs what crew 1 costs but is no crew ability: "Tap any number
/// of untapped creatures you control with total power 1 or more: You gain 1 life."
static ENGINE: CardDef = card(
    "Test Engine",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::crew(1)).effect(&gain_life(Players::You, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Firmament Sage's shape: "If it's neither day nor night, it becomes day as this creature
/// enters." and "Whenever day becomes night or night becomes day, you gain 50 life."
static SAGE: CardDef = card(
    "Test Sage",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(3),
        abilities: &[
            Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
            Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&gain_life(Players::You, 50)),
        ],
        cost: ManaCost::NONE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free instant: "It becomes night." (as The Celestus's second sentence reads).
static NIGHTFALL: CardDef = card(
    "Test Nightfall",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::ItBecomes(TimeOfDay::Night))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &VEHICLE, &PILOT, &RIDER, &MOUNT, &ENGINE, &SAGE, &NIGHTFALL,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Vehicle"),
    (2, "Test Pilot"),
    (3, "Test Rider"),
    (1, "Test Mount"),
    (1, "Test Engine"),
    (1, "Test Sage"),
    (2, "Test Nightfall"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

/// Activates the ability numbered `ability` of the permanent in `slot`, paying with the
/// creatures in `with` in order where the payment asks.
fn activate(g: &mut Game, slot: Slot, ability: u8, with: &[Slot]) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    });
    for &creature in with {
        if g.current().kind == DecisionKind::ChooseObject {
            g.pick_object(creature);
        }
    }
    // Two triggers of different abilities are put on the stack in an order their controller
    // chooses: the first offered goes on first.
    while g.current().kind == DecisionKind::TriggerOrder {
        g.choose(Choice(0));
    }
}

/// Resolves the top of the stack, both players passing, and lets the game settle.
fn resolve_one(g: &mut Game) {
    g.pass_both();
}

/// Resolves everything on the stack.
fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn power(g: &Game, slot: Slot) -> i64 {
    i64::from(g.s.derived(slot).power)
}

fn is_creature(g: &Game, slot: Slot) -> bool {
    g.s.derived(slot).types.contains(Types::CREATURE)
}

#[test]
fn crew_paid_with_two_creatures_triggers_each_once() {
    let mut g = game();
    let me = g.me;
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    let first = g.give(me, RIDER.name, Zone::Battlefield);
    let second = g.give(me, RIDER.name, Zone::Battlefield);
    let before = life(&g);
    activate(&mut g, vehicle, 1, &[first, second]);
    // The crew ability and the two riders' triggers above it.
    assert_eq!(g.s.stack().len(), 3);
    resolve_one(&mut g);
    resolve_one(&mut g);
    assert_eq!(life(&g), before + 20);
}

/// Veteran Motorist's ruling: its trigger resolves before the crew ability, so the Vehicle
/// becomes a creature already pumped.
#[test]
fn the_crews_trigger_resolves_before_the_crew_ability() {
    let mut g = game();
    let me = g.me;
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    let pilot = g.give(me, PILOT.name, Zone::Battlefield);
    let rider = g.give(me, RIDER.name, Zone::Battlefield);
    activate(&mut g, vehicle, 1, &[pilot, rider]);
    resolve_one(&mut g);
    resolve_one(&mut g);
    // Both triggers have resolved; the crew ability has not.
    assert_eq!(g.s.stack().len(), 1);
    assert!(!is_creature(&g, vehicle));
    resolve_all(&mut g);
    assert!(is_creature(&g, vehicle));
    assert_eq!(power(&g, vehicle), 4);
}

/// Veteran Motorist's ruling: the Vehicle gets +1/+1 even if the creature that crewed it left
/// the battlefield before its ability resolved.
#[test]
fn the_vehicle_is_pumped_after_its_pilot_leaves() {
    let mut g = game();
    let me = g.me;
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    let pilot = g.give(me, PILOT.name, Zone::Battlefield);
    let other = g.give(me, PILOT.name, Zone::Battlefield);
    activate(&mut g, vehicle, 1, &[pilot, other]);
    for slot in [pilot, other] {
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            Zone::Graveyard,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    }
    resolve_all(&mut g);
    assert!(is_creature(&g, vehicle));
    assert_eq!(power(&g, vehicle), 5);
}

/// CR 702.122e: "becomes crewed" means "a crew ability of this Vehicle resolves", so paying
/// the cost triggers nothing, and crewing a crewed Vehicle again triggers it again.
#[test]
fn becomes_crewed_triggers_on_resolution_and_again_for_each_crew() {
    let mut g = game();
    let me = g.me;
    let vehicle = g.give(me, VEHICLE.name, Zone::Battlefield);
    let first = g.give(me, PILOT.name, Zone::Battlefield);
    let second = g.give(me, PILOT.name, Zone::Battlefield);
    let before = life(&g);
    activate(&mut g, vehicle, 1, &[first, second]);
    resolve_one(&mut g);
    resolve_one(&mut g);
    assert_eq!(
        life(&g),
        before,
        "paying the crew cost is not becoming crewed"
    );
    // The crew ability resolves, and its "becomes crewed" trigger goes on the stack.
    resolve_one(&mut g);
    assert_eq!(g.s.stack().len(), 1);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 100);
    let mut board = g.s.board();
    board.set_tapped(first, false);
    board.set_tapped(second, false);
    activate(&mut g, vehicle, 1, &[first, second]);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 200);
}

#[test]
fn saddling_triggers_the_rider_and_then_the_mount() {
    let mut g = game();
    let me = g.me;
    let mount = g.give(me, MOUNT.name, Zone::Battlefield);
    let rider = g.give(me, RIDER.name, Zone::Battlefield);
    let before = life(&g);
    activate(&mut g, mount, 1, &[rider]);
    resolve_one(&mut g);
    assert_eq!(life(&g), before + 10);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 210);
}

/// Only a crew ability's cost crews: an ability that taps creatures with the same total power
/// crews no Vehicle.
#[test]
fn a_cost_shaped_like_crew_crews_nothing() {
    let mut g = game();
    let me = g.me;
    let engine = g.give(me, ENGINE.name, Zone::Battlefield);
    let rider = g.give(me, RIDER.name, Zone::Battlefield);
    let before = life(&g);
    activate(&mut g, engine, 0, &[rider]);
    assert_eq!(g.s.stack().len(), 1);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 1);
}

/// Firmament Sage's ruling: becoming day for the first time is no change from night, so it
/// doesn't trigger; night becoming day, or day night, does.
#[test]
fn day_becoming_night_triggers_but_neither_becoming_day_does_not() {
    let mut g = game();
    let me = g.me;
    assert_eq!(g.s.day_night(), DayNight::Neither);
    let sage = g.give(me, SAGE.name, Zone::Hand);
    let before = life(&g);
    g.pick(cast(sage));
    resolve_all(&mut g);
    let _ = g.decide();
    assert_eq!(g.s.day_night(), DayNight::Day);
    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(life(&g), before);
    g.main(me);
    let nightfall = g.give(me, NIGHTFALL.name, Zone::Hand);
    g.pick(cast(nightfall));
    resolve_one(&mut g);
    assert_eq!(g.s.day_night(), DayNight::Night);
    resolve_all(&mut g);
    assert_eq!(life(&g), before + 50);
}

/// "It becomes night" while it is night is no change.
#[test]
fn night_becoming_night_triggers_nothing() {
    let mut g = game();
    let me = g.me;
    g.s.set_day_night(&g.t, DayNight::Night);
    g.give(me, SAGE.name, Zone::Battlefield);
    let before = life(&g);
    let nightfall = g.give(me, NIGHTFALL.name, Zone::Hand);
    g.pick(cast(nightfall));
    resolve_all(&mut g);
    assert_eq!(life(&g), before);
    assert_eq!(g.s.day_night(), DayNight::Night);
}
