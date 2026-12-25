//! "Exile this artifact" as a cost of an ability of a permanent, and a modal ability whose modes
//! have the targets.

use vellum_card::effect::build::{destroy, exile, gain_life, target, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, CostPart, Face, ManaColor, ManaSet, Modal, Mode,
    ObjectAbility, TargetSpec, Types, Zone, mana as cost,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Opt, Payment, Profile};

const FACE: Face = Face {
    types: Types::ARTIFACT,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{1}, {T}, Exile this artifact: Choose one — Destroy target creature; or exile target
/// creature."
static FEATHER: CardDef = vellum_card::definition::card(
    "Test Feather",
    &[FACE.abilities(&[Ability::activated_modal(
        Cost::of(cost("{1}"), &[CostPart::TAP, CostPart::EXILE]),
        &Modal::choose_one(&[
            Mode::new(&destroy(target()), &[TargetSpec::creature()]),
            Mode::new(&exile(target()), &[TargetSpec::creature()]),
        ]),
    )])],
);

/// "{T}: Add {C}." and "{1}, Exile this artifact: You gain 2 life."
static VIAL: CardDef = vellum_card::definition::card(
    "Test Vial",
    &[FACE.abilities(&[
        Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(cost("{1}"), &[CostPart::EXILE])).effect(&gain_life(you(), 2)),
    ])],
);

static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..FACE
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &FEATHER, &VIAL, &BEAR]);
    let deck = &[
        (30, LAND.name),
        (4, FEATHER.name),
        (4, VIAL.name),
        (4, BEAR.name),
    ];
    let profile = Profile {
        payment: Payment::KeepMostPayable,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, deck, profile);
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    g
}

const fn activation(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    }
}

fn offered(g: &mut Game, option: Opt) -> bool {
    let d = g.current();
    index_of(&d, option).is_some()
}

/// See CR 700.2a: "If one of the modes would be illegal (due to an inability to choose legal
/// targets, for example), that mode can’t be chosen." With no mode to choose, the ability can't
/// be activated.
#[test]
fn a_modal_ability_needs_a_mode_with_a_legal_target() {
    let mut g = game();
    let feather = g.give(g.me, FEATHER.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(!offered(&mut g, activation(feather, 0)));
    g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(offered(&mut g, activation(feather, 0)));
}

/// See CR 601.2g: "Mana abilities must be activated before costs are paid." Because the ability's
/// cost only exiles the artifact and does not tap it, tapping it for `{C}` pays the `{1}` first.
#[test]
fn the_permanent_is_exiled_once_its_mana_is_paid() {
    let mut g = game();
    let vial = g.give(g.me, VIAL.name, Zone::Battlefield);
    assert!(offered(&mut g, activation(vial, 1)));
    g.pick(activation(vial, 1));
    assert_eq!(g.s.object(vial).zone(), Zone::Exile);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 22);
}
