//! A creature type chosen among a printed list as a permanent enters
//! (`Replacement::creature_type_from`), as "choose Elemental, Elf, ..., or Treefolk" says
//! ([CR 614.12a]): "If a replacement effect that modifies how a permanent enters the battlefield
//! requires a choice, that choice is made before the permanent enters the battlefield."
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a

use vellum_card::definition::card;
use vellum_card::{
    Ability, CardDef, ChosenKind, Face, Filter, ManaCost, Replacement, Subtype, Subtypes, Types,
};
use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::SubtypeWords;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Opt, Profile};

const TYPES: [Subtype; 8] = [
    Subtype::Elemental,
    Subtype::Elf,
    Subtype::Faerie,
    Subtype::Giant,
    Subtype::Goblin,
    Subtype::Kithkin,
    Subtype::Merfolk,
    Subtype::Treefolk,
];

static LISTED: CardDef = card(
    "Test Pennant",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::NONE)
        .abilities(&[Ability::replacing(&Replacement::creature_type_from(
            &Filter::AnyOf(&[
                Filter::Subtype(TYPES[0]),
                Filter::Subtype(TYPES[1]),
                Filter::Subtype(TYPES[2]),
                Filter::Subtype(TYPES[3]),
                Filter::Subtype(TYPES[4]),
                Filter::Subtype(TYPES[5]),
                Filter::Subtype(TYPES[6]),
                Filter::Subtype(TYPES[7]),
            ]),
        ))])],
);

/// A type that the list leaves out, though a card of the game has it.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Bear])),
        ..Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .cost(ManaCost::NONE)
    }],
);

/// Each of the eight is offered though no other card of the game names it, nothing else is, and
/// the permanent remembers the one chosen.
#[test]
fn each_listed_type_can_be_chosen_and_no_other() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &LISTED, &BEAR]);
    let deck = &[(30, LAND.name), (4, LISTED.name), (4, BEAR.name)];
    let mut chosen = Vec::new();
    for i in 0..TYPES.len() {
        let mut g = Game::with(&CARDS, deck, Profile::EXACT);
        let slot = g.give(g.me, LISTED.name, Zone::Hand);
        g.main(g.me);
        g.pick(cast(slot));
        g.pass_both();
        let d = g.current();
        assert_eq!(d.len(), TYPES.len());
        let choice = Choice::at(i);
        let Some(Opt::Number(n)) = d.candidates.option(choice) else {
            panic!("a creature type by its number");
        };
        g.choose(choice);
        let remembered = g.s.chosen_of(slot, ChosenKind::CreatureType);
        assert_eq!(remembered, Some(ChosenValue::CreatureType(Some(n))));
        chosen.push(g.t.subtypes().subtype(n).unwrap());
    }
    assert!(TYPES.iter().all(|subtype| chosen.contains(subtype)));
}
