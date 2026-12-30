//! "Join forces — Starting with you, each player may pay any amount of mana", followed by each
//! player's search for up to X cards (CR 608.2c): the search and the shuffle are instructed even
//! when the total is zero.

use vellum_card::effect::build::{each_player, for_each_player, that_player};
use vellum_card::{Amount, Effect, Found, Types};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Event;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile, Scratch};

static VOYAGE: CardDef = vellum_card::definition::card(
    "Test Voyage",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::join_mana(&for_each_player(
                each_player(),
                &Effect::Search {
                    player: that_player(),
                    filter: Filter::Types(Types::LAND),
                    count: Amount::ThatMany,
                    found: Found::OntoBattlefieldTapped,
                },
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &VOYAGE]);
const DECK: &Decklist = &[(30, "Test Land"), (2, "Test Voyage")];

#[test]
fn a_total_of_zero_still_has_every_player_search_and_shuffle() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, VOYAGE.name, Zone::Hand);
    g.main(me);
    g.pick(cast(spell));
    g.x = Scratch::recording();
    g.pass_both();
    let shuffled: Vec<Seat> = (g.x.events.drain())
        .filter_map(|event| match event {
            Event::LibraryShuffled { player } => Some(player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, [me, them]);
}
