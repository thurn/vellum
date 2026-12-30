//! "Sacrifice a Swamp and a Forest" ([`vellum_card::CostPart::sacrifice_one_of_each`]) in the cost
//! of an ability of a card in a graveyard: when it can be paid, and what each pick is offered.
//! Then "each player chooses a Swamp and a Forest they control", made by each player in turn
//! ([`vellum_card::ChoiceEffect::EachPlayerChoosesOneOfEach`]).

use vellum_card::SubtypeWords;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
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

/// "Sacrifice a Swamp, a Forest, and this land: You gain 1 life", on a land that is a Swamp.
static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Swamp])),
        abilities: &[Ability::activated(Cost::of_parts(&[
            CostPart::sacrifice_one_of_each(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Forest),
            ]),
            CostPart::SACRIFICE,
        ]))
        .effect(&gain_life(you(), 1))],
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

static KINDS: [Filter; 2] = [
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Forest),
];

/// "Each player chooses a Swamp and a Forest they control, then sacrifices the other lands."
static RUIN: CardDef = card(
    "Test Ruin",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach {
                players: Players::EachPlayer,
                zone: vellum_card::Zone::Battlefield,
                among: &KINDS,
                prompt: vellum_card::Prompt::new(vellum_card::Purpose::Choose).most(1),
            }),
            Effect::Sacrifice(Objects::ExceptThose(&permanents(Filter::Types(
                Types::LAND,
            )))),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Each player separates the lands they control into two piles. ... Destroy all lands in the
/// chosen piles. Tap all lands in the other piles."
static BEND: CardDef = card(
    "Test Bend",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::Choice(
            ChoiceEffect::SeparateEachChosenByOpponent {
                among: Filter::Types(Types::LAND),
            },
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &LORD, &SHRINE, &SWAMP, &FOREST, &TOMB, &RUIN, &BEND]);
const DECK: &Decklist = &[
    (26, "Test Land"),
    (2, "Test Bend"),
    (2, "Test Ruin"),
    (2, "Test Shrine"),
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

/// Each player chooses from their own lands, one land may fill both kinds, and a player with one
/// candidate for each kind is asked nothing (see CR 608.2d and CR 305.6). Nothing is sacrificed
/// until everyone has chosen.
#[test]
fn each_player_chooses_from_their_own_lands() {
    let (mut g, _, mine) = game(&[&SWAMP, &FOREST, &TOMB, &LAND]);
    let them = g.them;
    let theirs: Vec<Slot> = [&TOMB, &LAND]
        .iter()
        .map(|def| g.give(them, def.name, Zone::Battlefield))
        .collect();
    let ruin = g.give(g.me, RUIN.name, Zone::Hand);
    let d = g.current();
    g.choose(index_of(&d, cast(ruin)).expect("a free sorcery"));
    g.pass_both();
    assert_eq!(g.decide().player, g.me);
    g.pick_object(mine[2]);
    let zones = |g: &Game, lands: &[Slot]| -> Vec<Zone> {
        lands.iter().map(|&land| g.s.object(land).zone()).collect()
    };
    let (field, yard) = (Zone::Battlefield, Zone::Graveyard);
    assert_eq!(zones(&g, &mine), [field; 4]);
    g.pick_object(mine[2]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(zones(&g, &mine), [yard, yard, field, yard]);
    assert_eq!(zones(&g, &theirs), [field, yard]);
}

/// Every player separates before anyone chooses a pile; then the chosen piles are destroyed and
/// the lands of the other piles tapped (see CR 700.3a and CR 101.4).
#[test]
fn an_opponent_chooses_which_pile_is_destroyed_and_the_other_is_tapped() {
    let (mut g, _, mine) = game(&[&SWAMP, &FOREST]);
    let them = g.them;
    let theirs: Vec<Slot> = [&SWAMP, &FOREST]
        .iter()
        .map(|def| g.give(them, def.name, Zone::Battlefield))
        .collect();
    let bend = g.give(g.me, BEND.name, Zone::Hand);
    let d = g.current();
    g.choose(index_of(&d, cast(bend)).expect("a free sorcery"));
    g.pass_both();
    let mut steps = Vec::new();
    // Each puts one land into the first pile and is done.
    for land in [mine[0], theirs[0]] {
        for opt in [Opt::Object(land), Opt::Done] {
            let d = g.decide();
            assert_eq!(d.prompt.purpose, Purpose::SeparateRevealed);
            g.choose(index_of(&d, opt).unwrap_or_else(|| panic!("{opt:?} not in {d:?}")));
        }
    }
    // Their pile of my lands: the first. My pile of theirs: the second.
    for pile in [0, 1] {
        let d = g.decide();
        steps.push((d.player, d.prompt.purpose));
        g.choose(Choice::at(pile));
    }
    assert_eq!(
        steps,
        [them, g.me].map(|seat| (seat, Purpose::ChooseRevealedPile))
    );
    let state = |g: &Game, land: Slot| (g.s.object(land).zone(), g.s.object(land).is_tapped());
    let (field, yard) = (Zone::Battlefield, Zone::Graveyard);
    assert_eq!(state(&g, mine[0]).0, yard);
    assert_eq!(state(&g, mine[1]), (field, true));
    assert_eq!(state(&g, theirs[0]), (field, true));
    assert_eq!(state(&g, theirs[1]).0, yard);
}

/// The source goes with the other two, and never stands for one of them.
#[test]
fn the_source_sacrificed_beside_them_is_neither_kind() {
    for (others, able) in [
        (&[&FOREST][..], false),
        (&[&TOMB], false),
        (&[&SWAMP, &FOREST], true),
        (&[&TOMB, &FOREST], true),
    ] {
        let (mut g, _, lands) = game(others);
        let shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
        let activate = activation(&mut g, shrine);
        assert_eq!(activate.is_some(), able);
        let Some(activate) = activate else { continue };
        g.choose(activate);
        assert!(!offered(&mut g).contains(&SHRINE.name));
        g.pick_object(lands[0]);
        if g.current().kind == DecisionKind::ChooseObject {
            g.pick_object(lands[1]);
        }
        for slot in [shrine, lands[0], lands[1]] {
            assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
        }
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 21);
    }
}
