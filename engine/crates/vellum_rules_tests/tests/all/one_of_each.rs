//! "Sacrifice a Swamp and a Forest" ([`vellum_card::CostPart::sacrifice_one_of_each`]) in the cost
//! of an ability of a card in a graveyard: when it can be paid, and what each pick is offered.

use vellum_card::SubtypeWords;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::Purpose;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand."
static LORD: CardDef = card(
    "Test Lord",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice_one_of_each(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Forest),
            ])]))
            .in_graveyard()
            .effect(&return_to_hand(this())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn land(subtypes: Subtypes) -> [Face; 1] {
    [Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(subtypes),
        ..Face::EMPTY
    }]
}

static SWAMP: CardDef = card("Test Swamp", &land(Subtypes::of(&[Subtype::Swamp])));
static FOREST: CardDef = card("Test Forest", &land(Subtypes::of(&[Subtype::Forest])));
static TOMB: CardDef = card(
    "Test Tomb",
    &land(Subtypes::of(&[Subtype::Swamp, Subtype::Forest])),
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LORD, &SWAMP, &FOREST, &TOMB]);
const DECK: &Decklist = &[
    (32, "Test Land"),
    (2, "Test Lord"),
    (4, "Test Swamp"),
    (4, "Test Forest"),
    (4, "Test Tomb"),
];

/// A game with the Lord in player 1's graveyard and `lands` on their battlefield.
fn game(lands: &[&CardDef]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let lord = g.give(g.me, LORD.name, Zone::Graveyard);
    let lands = (lands.iter())
        .map(|def| g.give(g.me, def.name, Zone::Battlefield))
        .collect();
    (g, lord, lands)
}

/// The answer that activates the ability of the Lord in `lord`, if it is offered.
fn activation(g: &mut Game, lord: Slot) -> Option<Choice> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == lord))
        .and_then(|opt| index_of(&d, opt))
}

fn can_activate(lands: &[&CardDef]) -> bool {
    let (mut g, lord, _) = game(lands);
    activation(&mut g, lord).is_some()
}

/// The names of the lands the open pick offers, in order.
fn offered(g: &mut Game) -> Vec<&'static str> {
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Sacrifice);
    let mut names: Vec<&str> = (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .map(|slot| g.s.definition_name(&g.t, slot))
        .collect();
    names.sort_unstable();
    names
}

/// See CR 118.3. Two lands are needed, one for each kind, whatever other types they have: "Even if
/// one of the lands you sacrifice is both a Swamp and a Forest, you have to sacrifice another land
/// that is a Swamp or a Forest."
#[test]
fn each_kind_needs_a_land_of_its_own() {
    for (lands, able) in [
        (&[&SWAMP, &FOREST][..], true),
        (&[&TOMB, &TOMB], true),
        (&[&TOMB, &SWAMP], true),
        (&[&TOMB, &FOREST], true),
        (&[&TOMB], false),
        (&[&SWAMP, &SWAMP, &SWAMP], false),
        (&[&FOREST, &FOREST], false),
        (&[], false),
    ] {
        let names: Vec<&str> = lands.iter().map(|def| def.name).collect();
        assert_eq!(can_activate(lands), able, "{names:?}");
    }
}

/// Another player's lands pay nothing (see CR 701.21a).
#[test]
fn a_land_another_player_controls_does_not_count() {
    let (mut g, lord, _) = game(&[&SWAMP]);
    let them: Seat = g.them;
    g.give(them, FOREST.name, Zone::Battlefield);
    assert_eq!(activation(&mut g, lord), None);
}

/// Each pick is offered only what leaves a land for the other kind, and both go together.
#[test]
fn a_kind_already_filled_is_not_offered_again() {
    let (mut g, lord, lands) = game(&[&SWAMP, &SWAMP, &FOREST, &TOMB]);
    let activate = activation(&mut g, lord).expect("a Swamp and a Forest");
    g.choose(activate);
    assert_eq!(offered(&mut g), [FOREST.name, SWAMP.name, TOMB.name]);
    g.pick_object(lands[0]);
    assert_eq!(g.s.object(lands[0]).zone(), Zone::Battlefield);
    // The other Swamp would leave no Forest.
    assert_eq!(offered(&mut g), [FOREST.name, TOMB.name]);
    g.pick_object(lands[3]);
    let zones: Vec<Zone> = lands.iter().map(|&land| g.s.object(land).zone()).collect();
    let (field, yard) = (Zone::Battlefield, Zone::Graveyard);
    assert_eq!(zones, [yard, field, field, yard]);
    g.pass_both();
    assert_eq!(g.s.object(lord).zone(), Zone::Hand);
}

/// A land of both types leaves either kind for the second pick.
#[test]
fn a_land_of_both_kinds_leaves_either_for_the_second_pick() {
    let (mut g, lord, lands) = game(&[&SWAMP, &FOREST, &TOMB]);
    let activate = activation(&mut g, lord).expect("a Swamp and a Forest");
    g.choose(activate);
    g.pick_object(lands[2]);
    assert_eq!(offered(&mut g), [FOREST.name, SWAMP.name]);
    g.pick_object(lands[1]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(lands[0]).zone(), Zone::Battlefield);
}
