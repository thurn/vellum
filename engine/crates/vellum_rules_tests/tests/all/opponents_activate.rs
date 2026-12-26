//! "Only your opponents may activate this ability and only as a sorcery", with test-only cards.

use vellum_card::definition::card;
use vellum_card::effect::build::{destroy, gain_life, this, you};
use vellum_card::{Ability, CardDef, Cost, Face, ObjectAbility, Types, mana};

use super::cast::{Game, ISLAND, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "{2}: Destroy this enchantment. Only your opponents may activate this ability and only as a
/// sorcery." and "{0}: You gain 1 life."
static CURSE: CardDef = card(
    "Opponents Curse",
    &[Face {
        cost: mana("{9}"),
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::activated(Cost::mana(mana("{2}")))
                .effect(&destroy(this()))
                .as_a_sorcery()
                .opponents_only(),
            Ability::activated(Cost::mana(mana("{0}"))).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&ISLAND, &CURSE]);
const DECK: &Decklist = &[(30, ISLAND.name), (4, CURSE.name)];

fn ability(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

/// A game in which `me` controls the [`CURSE`] and each player two Islands, and the other player.
fn cursed() -> (Game, Slot, Seat) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let them = g.s.next_player(me);
    let curse = g.give(me, CURSE.name, Zone::Battlefield);
    for player in [me, them] {
        for _ in 0..2 {
            g.give(player, ISLAND.name, Zone::Battlefield);
        }
    }
    (g, curse, them)
}

#[test]
fn the_opponent_activates_it_on_their_own_turn_alone() {
    let (mut g, curse, them) = cursed();
    // Its controller has the other ability and not this one, on their own main phase.
    let d = g.current();
    assert_eq!(d.player, g.me);
    assert!(index_of(&d, ability(curse, 0)).is_none());
    assert!(index_of(&d, ability(curse, 1)).is_some());

    g.main(them);
    let d = g.current();
    assert_eq!(d.player, them);
    assert!(index_of(&d, ability(curse, 1)).is_none());
    g.pick(ability(curse, 0));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    let entry = g.s.stack().last().expect("the ability");
    assert_eq!(entry.controller(), them);
    g.pass_both();
    assert_eq!(g.s.object(curse).zone(), Zone::Graveyard);
}

/// "Only as a sorcery" is about the player who activates it: not in their upkeep.
#[test]
fn it_waits_for_a_main_phase() {
    let (mut g, curse, them) = cursed();
    g.at(them, TurnStep::Upkeep);
    let d = g.current();
    assert!(d.player != them || index_of(&d, ability(curse, 0)).is_none());
}
