//! "Starting with you, each player chooses ...": the choices of an instruction every player
//! carries out begin with the ability's controller instead of the active player (CR 101.4), and
//! what the players chose is then exiled together.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// Each player chooses up to one creature the opponents of the ability's controller control.
static CHOICE: Effect = may_choose(
    that_player(),
    cards_in(
        Zone::Battlefield,
        &Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ),
    Prompt::new(Purpose::Choose).most(1),
);

/// The same choice as an instant, in the order from its caster and in the ordinary turn order.
static FROM_YOU: CardDef = card(
    "Test From You",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&sequence(&[
            starting_with_you(Players::EachPlayer, &CHOICE),
            exile(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static FROM_ACTIVE: CardDef = card(
    "Test From Active",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&sequence(&[
            for_each_player(Players::EachPlayer, &CHOICE),
            exile(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A second kind of creature, so that the two of the opponent are not interchangeable.
static OX: CardDef = card(
    "Test Ox",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &FROM_YOU, &FROM_ACTIVE, &BEAR, &OX]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test From You"),
    (2, "Test From Active"),
    (3, "Test Bear"),
    (3, "Test Ox"),
];

/// On the opponent's turn, with a creature of mine and two of theirs in play, I cast `spell`
/// and it asks its first question.
fn asked(spell: &str) -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bears = [(me, &BEAR), (them, &BEAR), (them, &OX)]
        .map(|(player, card)| g.give(player, card.name, Zone::Battlefield));
    let spell = g.give(me, spell, Zone::Hand);
    g.main(them);
    g.pick(Opt::Pass);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    (g, bears)
}

/// The open question, whether to choose a creature, answered yes and then with `creature`.
fn chooses(g: &mut Game, creature: Slot) {
    g.pick(Opt::Yes);
    g.pick_object(creature);
}

#[test]
fn the_controller_chooses_first_on_another_players_turn() {
    let (mut g, _) = asked(FROM_YOU.name);
    assert_eq!(g.current().player, g.me);
    let (mut g, _) = asked(FROM_ACTIVE.name);
    assert_eq!(g.current().player, g.them);
}

#[test]
fn what_both_players_chose_leaves_together() {
    let (mut g, [mine, first, second]) = asked(FROM_YOU.name);
    g.pick(Opt::Yes);
    let d = g.current();
    assert!(object_index(&d, mine).is_none(), "not an opponent's");
    g.pick_object(first);
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert_eq!(g.current().player, g.them);
    chooses(&mut g, second);
    let zones = [mine, first, second].map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Battlefield, Zone::Exile, Zone::Exile]);
}

#[test]
fn a_permanent_may_be_chosen_twice() {
    let (mut g, [mine, first, second]) = asked(FROM_YOU.name);
    chooses(&mut g, first);
    chooses(&mut g, first);
    let zones = [mine, first, second].map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Battlefield, Zone::Exile, Zone::Battlefield]);
}
