//! "Sacrifice three artifact tokens with different names"
//! ([`vellum_card::CostPart::sacrifice_different_names`]): when it can be paid, what each pick is
//! offered, and what may pay beside the mana and the {T} of the same cost.

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, you};
use vellum_card::{Ability, CardDef, Cost, CostPart, Face, Filter, ObjectAbility, Types, mana};

use super::cast::{Game, ISLAND, TREASURE, index_of};
use crate::facade::card::Purpose;
use crate::facade::ids::{Slot, SlotId};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

/// Artifact. "{3}, {T}, Sacrifice three artifact tokens with different names: Draw a card."
static FORGE: CardDef = card(
    "Test Forge",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_different_names(
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Token]),
                    3,
                ),
            ],
        ))
        .effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

static ARTIFACT: [Face; 1] = [Face {
    types: Types::ARTIFACT,
    ..Face::EMPTY
}];
static GEAR: CardDef = card("Test Gear", &ARTIFACT);
static LENS: CardDef = card("Test Lens", &ARTIFACT);
static LEVER: CardDef = card("Test Lever", &ARTIFACT);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &TREASURE, &FORGE, &GEAR, &LENS, &LEVER]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (4, "Test Treasure"),
    (4, "Test Forge"),
    (8, "Test Gear"),
    (4, "Test Lens"),
    (4, "Test Lever"),
];

/// A game in which player 1 has the Forge, `lands` Islands and a token copy of each of `tokens`.
fn game(lands: usize, tokens: &[&CardDef]) -> (Game, Opt, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, FORGE.name, Zone::Battlefield);
    for _ in 0..lands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    let tokens = tokens.iter().map(|def| token(&mut g, def.name)).collect();
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    (g, activate, tokens)
}

/// A token copy of the card `name` on `g.me`'s battlefield.
fn token(g: &mut Game, name: &str) -> Slot {
    let card = *(g.s.library(g.me).iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("a card to copy");
    let what = g.s.copiable(card);
    let slot = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot");
    g.s.make_token(&g.t, slot, g.me, what).unwrap();
    g.s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    slot
}

fn can_activate(lands: usize, tokens: &[&CardDef]) -> bool {
    let (mut g, activate, _) = game(lands, tokens);
    index_of(&g.current(), activate).is_some()
}

/// The names of the permanents the open pick offers, in order.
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

/// See CR 118.3: the names are counted, not the permanents.
#[test]
fn three_names_are_needed_however_many_permanents_there_are() {
    assert!(can_activate(3, &[&GEAR, &LENS, &LEVER]));
    assert!(!can_activate(3, &[&GEAR, &LENS]));
    assert!(!can_activate(
        3,
        &[&GEAR, &GEAR, &GEAR, &GEAR, &GEAR, &LENS]
    ));
}

/// Cards of the same names on the battlefield are no tokens.
#[test]
fn a_permanent_that_is_no_token_does_not_count() {
    let (mut g, activate, _) = game(3, &[&GEAR, &LENS]);
    g.give(g.me, LEVER.name, Zone::Battlefield);
    assert!(index_of(&g.current(), activate).is_none());
}

/// Each pick leaves out the names already picked.
#[test]
fn a_name_already_picked_is_not_offered_again() {
    let (mut g, activate, tokens) = game(3, &[&GEAR, &GEAR, &LENS, &LEVER, &TREASURE]);
    g.pick(activate);
    assert_eq!(
        offered(&mut g),
        [GEAR.name, LENS.name, LEVER.name, TREASURE.name]
    );
    g.pick_object(tokens[2]);
    assert_eq!(offered(&mut g), [GEAR.name, LEVER.name, TREASURE.name]);
    // Nothing leaves until the last is picked: they are sacrificed together.
    assert_eq!(g.s.object(tokens[2]).zone(), Zone::Battlefield);
    g.pick_object(tokens[3]);
    assert_eq!(offered(&mut g), [GEAR.name, TREASURE.name]);
    g.pick_object(tokens[4]);
    let left = |slot: Slot| g.s.object(slot).zone() != Zone::Battlefield;
    assert_eq!(
        tokens.iter().map(|&t| left(t)).collect::<Vec<_>>(),
        [false, false, true, true, true]
    );
}

/// A Treasure sacrificed for mana is not there to be one of the three.
#[test]
fn a_treasure_pays_the_mana_or_the_sacrifice_and_not_both() {
    assert!(!can_activate(2, &[&TREASURE, &GEAR, &LENS]));
    assert!(can_activate(3, &[&TREASURE, &GEAR, &LENS]));
    // A fourth name frees the Treasure for the mana, and so does a second Treasure.
    assert!(can_activate(2, &[&TREASURE, &GEAR, &LENS, &LEVER]));
    assert!(can_activate(2, &[&TREASURE, &TREASURE, &GEAR, &LENS]));
}

/// A token copy of the permanent that has the ability is tapped for the cost and may be
/// sacrificed for it too.
#[test]
fn a_token_with_the_ability_pays_both_the_tap_and_the_sacrifice() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..3 {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    let [slot, gear, lens] = [&FORGE, &GEAR, &LENS].map(|def| token(&mut g, def.name));
    let before = g.s.library(g.me).len();
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    // The source is tapped by then, and is offered all the same. The last pick is the only one
    // left, so nobody is asked.
    assert!(g.s.object(slot).is_tapped());
    g.pick_object(slot);
    g.pick_object(gear);
    for paid in [slot, gear, lens] {
        assert_ne!(g.s.object(paid).zone(), Zone::Battlefield);
    }
    g.pass_both();
    assert_eq!(g.s.library(g.me).len(), before - 1);
}
