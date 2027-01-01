//! "Each player chooses a card in their hand. Then each player reveals their chosen card." Each
//! card is revealed by the player who holds it (see CR 701.20a), not by the spell's controller.

use vellum_card::effect::build::{
    cards_in, choose_cards_among, each_player, for_each_player, reveal, sequence, that_player,
    those,
};
use vellum_card::{Filter, Players};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::replacement::event::Event;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile, Scratch};

static PARLEY: CardDef = vellum_card::definition::card(
    "Test Parley",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            for_each_player(
                each_player(),
                &choose_cards_among(
                    that_player(),
                    cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any),
                    1,
                ),
            ),
            reveal(those()),
        ]))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PARLEY]);
const DECK: &Decklist = &[(40, LAND.name), (4, PARLEY.name)];

#[test]
fn each_player_reveals_their_own_chosen_card() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let (me, them) = (g.me, g.them);
    let chosen = [me, them].map(|player| g.give(player, LAND.name, Zone::Hand));
    let spell = g.give(me, PARLEY.name, Zone::Hand);
    g.main(me);
    g.pick(cast(spell));
    g.pass_both();
    while g.current().kind != DecisionKind::Priority {
        let chooser = usize::from(g.current().player == them);
        g.pick_object(chosen[chooser]);
    }
    let mut revealed: Vec<_> = (g.x.events.drain())
        .filter_map(|event| match event {
            Event::Reveal { player, slot, .. } => Some((player, slot)),
            _ => None,
        })
        .collect();
    revealed.sort_by_key(|&(_, slot)| slot != chosen[0]);
    assert_eq!(revealed, [(me, chosen[0]), (them, chosen[1])]);
}
