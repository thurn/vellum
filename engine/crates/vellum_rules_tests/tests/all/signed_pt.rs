//! "Gets -X/-X": a change to power and toughness by an amount that lowers them
//! (`Modification::ModifyPtBy` with `PtSigns::Minus`). A resolving spell settles the amount
//! once (Death Wind's shape); a static ability reads it as the layers apply, here a life total
//! (Death's Shadow's shape: "This creature gets -X/-X, where X is your life total").

use vellum_card::effect::build::{modify, target};
use vellum_card::{
    Ability, Amount, CardDef, Duration, Effect, Face, Filter, LayerSpec, ManaCost, Modification,
    Objects, Players, SpecIx, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::state::{Continuous, LayerChange, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

static LIFE: Amount = Amount::Life(Players::You);

/// A 13/13: "This creature gets -X/-X, where X is your life total."
static SHADOW: CardDef = CardDef {
    name: "Test Shadow",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(13),
        toughness: Some(13),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::minus_pt_by(&LIFE, &LIFE)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Target creature gets -X/-X until end of turn."
static WIND_EFFECT: Effect = modify(
    target(),
    &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
    Duration::EndOfTurn,
);

/// An instant costing {X} with Death Wind's text.
static WIND: CardDef = CardDef {
    name: "Test Wind",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::X,
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&WIND_EFFECT)],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LANDS_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
});

/// A sorcery costing {0}: "Target creature gets -X/-X until end of turn, where X is the number
/// of lands you control."
static WITHER: CardDef = CardDef {
    name: "Test Wither",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        has_mana_cost: true,
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &LANDS_YOU_CONTROL,
                    &LANDS_YOU_CONTROL,
                )],
                Duration::EndOfTurn,
            ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A vanilla creature of the given size.
const fn creature(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

static THREE: CardDef = creature(
    "Test Three",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static FOUR: CardDef = creature(
    "Test Four",
    &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SHADOW, &WIND, &WITHER, &THREE, &FOUR]);

const DECK: &Decklist = &[
    (12, "Test Land"),
    (1, "Test Shadow"),
    (2, "Test Wind"),
    (1, "Test Wither"),
    (2, "Test Three"),
    (2, "Test Four"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn lands(g: &mut Game, n: u8) {
    for _ in 0..n {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
}

/// The power and toughness of `slot`, with the layers applied.
fn pt(g: &mut Game, slot: Slot) -> (i8, i8) {
    g.current();
    (g.s.power(&g.t, slot), g.s.toughness(&g.t, slot))
}

/// Casts `spell` at `creature` for X `x` and lets it resolve.
fn cast_at(g: &mut Game, spell: Slot, x: Option<u8>, creature: Slot) {
    g.pick(cast(spell));
    if let Some(x) = x
        && g.current().kind == DecisionKind::X
    {
        g.pick(Opt::Number(x));
    }
    if g.current().kind == DecisionKind::Target {
        g.pick_object(creature);
    }
    g.pass_both();
}

/// Death Wind for X = 3 puts a 3/3 into its owner's graveyard and leaves a 4/4 as a 1/1, and
/// for X = 0 changes nothing.
#[test]
fn minus_x_lowers_power_and_toughness_by_x() {
    let mut g = game();
    lands(&mut g, 3);
    let three = g.give(g.them, THREE.name, Zone::Battlefield);
    let wind = g.give(g.me, WIND.name, Zone::Hand);
    cast_at(&mut g, wind, Some(0), three);
    assert_eq!(pt(&mut g, three), (3, 3), "X = 0 changes nothing");

    let mut g = game();
    lands(&mut g, 3);
    let three = g.give(g.them, THREE.name, Zone::Battlefield);
    let wind = g.give(g.me, WIND.name, Zone::Hand);
    cast_at(&mut g, wind, Some(3), three);
    g.decide();
    assert_eq!(g.s.object(three).zone(), Zone::Graveyard, "toughness 0");

    let mut g = game();
    lands(&mut g, 3);
    let four = g.give(g.them, FOUR.name, Zone::Battlefield);
    let wind = g.give(g.me, WIND.name, Zone::Hand);
    cast_at(&mut g, wind, Some(3), four);
    assert_eq!(pt(&mut g, four), (1, 1));
}

/// A resolving spell's amount is read once, as its effect begins (see CR 608.2h): more lands
/// later do not lower the creature further.
#[test]
fn a_resolving_minus_amount_is_read_once() {
    let mut g = game();
    lands(&mut g, 2);
    let four = g.give(g.them, FOUR.name, Zone::Battlefield);
    let wither = g.give(g.me, WITHER.name, Zone::Hand);
    cast_at(&mut g, wither, None, four);
    assert_eq!(pt(&mut g, four), (2, 2));
    lands(&mut g, 2);
    assert_eq!(pt(&mut g, four), (2, 2), "settled at two lands");
}

/// The static amount reads its controller's life as the layers apply: a life gain and a life
/// loss each mark the layer results stale with no other change, and the creature follows.
#[test]
fn a_static_minus_amount_follows_your_life_total() {
    let mut g = game();
    g.s.board().set_life(g.me, 5);
    let shadow = g.give(g.me, SHADOW.name, Zone::Battlefield);
    assert_eq!(pt(&mut g, shadow), (8, 8));
    g.s.gain_life(g.me, 3).unwrap();
    assert!(
        g.s.is_derived_stale(),
        "a life gain marks the results stale"
    );
    assert_eq!(pt(&mut g, shadow), (5, 5));
    g.s.lose_life(g.me, 6).unwrap();
    assert!(
        g.s.is_derived_stale(),
        "a life loss marks the results stale"
    );
    assert_eq!(pt(&mut g, shadow), (11, 11));
    g.s.lose_life(g.them, 4).unwrap();
    assert_eq!(
        pt(&mut g, shadow),
        (11, 11),
        "an opponent's life is not read"
    );
}

/// At 13 life or more the creature's toughness is 0 or less, and a state-based action puts it
/// into its owner's graveyard. There it is 13/13: its ability applies only on the
/// battlefield.
#[test]
fn life_of_13_puts_the_creature_into_the_graveyard_where_it_is_13_13() {
    let mut g = game();
    g.s.board().set_life(g.me, 5);
    let shadow = g.give(g.me, SHADOW.name, Zone::Battlefield);
    assert_eq!(pt(&mut g, shadow), (8, 8));
    g.s.gain_life(g.me, 8).unwrap();
    g.decide();
    assert_eq!(g.s.object(shadow).zone(), Zone::Graveyard);
    assert_eq!(pt(&mut g, shadow), (13, 13));
}

/// A negative life total reads as 0 (see CR 107.1b), so the creature is its full 13/13. The
/// player would lose the game, so the layers alone are applied here, as they would be for a
/// player who can't lose the game.
#[test]
fn a_negative_life_total_reads_as_zero() {
    let mut g = game();
    g.s.board().set_life(g.me, 1);
    let shadow = g.give(g.me, SHADOW.name, Zone::Battlefield);
    assert_eq!(pt(&mut g, shadow), (12, 12));
    g.s.lose_life(g.me, 4).unwrap();
    assert_eq!(pt(&mut g, shadow), (13, 13));
}

/// "Your life total" is the life of the permanent's controller: a player who gains control of
/// it makes it read theirs.
#[test]
fn gaining_control_reads_the_new_controllers_life() {
    let mut g = game();
    g.s.board().set_life(g.me, 5);
    g.s.board().set_life(g.them, 10);
    let shadow = g.give(g.me, SHADOW.name, Zone::Battlefield);
    assert_eq!(pt(&mut g, shadow), (8, 8));
    let permanent = g.s.permanent_at(shadow).unwrap();
    g.s.start_effect(
        g.s.card_really_is(shadow),
        Continuous::Layer(permanent, LayerChange::Control(g.them)),
        crate::facade::state::Duration::Indefinite,
    )
    .unwrap();
    assert_eq!(pt(&mut g, shadow), (3, 3));
}

/// A rollout aims a spell that helps its target at its own creatures, and one that harms it at
/// an opponent's: "-X/-X" harms, "+X/+X" helps.
#[test]
fn minus_x_harms_its_target() {
    static RAISE: Effect = modify(
        target(),
        &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    );
    assert!(!WIND_EFFECT.helps_target(SpecIx::new(0)));
    assert!(RAISE.helps_target(SpecIx::new(0)));
}
