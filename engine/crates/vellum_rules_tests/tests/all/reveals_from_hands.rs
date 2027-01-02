//! "Each player chooses a card in their hand. Then each player reveals their chosen card." Each
//! card is revealed by the player who holds it (see CR 701.20a), not by the spell's controller.

use vellum_card::effect::build::{
    cards_in, choose_at_random, choose_cards_among, each_player, for_each_player, hand_of, reveal,
    sequence, target_player, that_player, those,
};
use vellum_card::{Filter, Players, TargetSpec};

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

static SPY_SPELL: CardDef = vellum_card::definition::card(
    "Test Random Hand Reveal",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
            ]))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PARLEY, &SPY_SPELL]);
const DECK: &Decklist = &[(40, LAND.name), (4, PARLEY.name), (4, SPY_SPELL.name)];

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

#[test]
fn opponent_reveals_a_card_at_random_from_their_hand() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let (me, them) = (g.me, g.them);
    let their_card = g.give(them, LAND.name, Zone::Hand);
    let spell = g.give(me, SPY_SPELL.name, Zone::Hand);
    g.main(me);
    g.pick(cast(spell));
    g.pass_both();
    let revealed: Vec<_> = (g.x.events.drain())
        .filter_map(|event| match event {
            Event::Reveal {
                player,
                slot,
                public_look,
                ..
            } => Some((player, slot, public_look)),
            _ => None,
        })
        .collect();
    assert!(
        !revealed.is_empty(),
        "expected a reveal event for the opponent's hand"
    );
    assert!(
        revealed
            .iter()
            .all(|&(player, _, public_look)| player == them && public_look),
        "expected opponent as revealer with public_look, got {revealed:?}"
    );
    assert!(
        revealed.iter().any(|&(_, slot, _)| slot == their_card)
            || g.s.object(revealed[0].1).zone() == Zone::Hand,
        "expected a card in opponent's hand, got {revealed:?}"
    );
}
