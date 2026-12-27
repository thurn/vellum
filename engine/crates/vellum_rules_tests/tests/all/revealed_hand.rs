//! Playing with a hand revealed ([`PlayerRules::HAND_REVEALED`], CR 701.20a): every player knows
//! the cards of an opponent's hand and each card put there later, the hand of the player who
//! controls the ability stays hidden, and a card drawn once the ability has gone is hidden again.

use vellum_card::effect::build::draw;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, Face, Governed, ManaCost, PlayerRules, Players, RuleChange, Types, When,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

/// "Your opponents play with their hands revealed."
static MIND_READER: CardDef = card(
    "Test Mind Reader",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::HAND_REVEALED),
            when: When::AsUsual,
        })])],
);
/// "Each player draws a card."
static ALL_DRAW: CardDef = card(
    "Test All Draw",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(Players::EachPlayer, 1))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &MIND_READER, &ALL_DRAW]);
const DECK: &Decklist = &[(56, LAND.name), (2, MIND_READER.name), (2, ALL_DRAW.name)];

fn hand(g: &Game, player: Seat) -> Vec<Slot> {
    g.s.hand_by_definition(player).iter().copied().collect()
}

/// Has each player draw a card, and returns the card each drew.
fn all_draw(g: &mut Game) -> (Slot, Slot) {
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, ALL_DRAW.name, Zone::Hand);
    g.pick(cast(spell));
    let tops = [me, them].map(|p| *g.s.library(p).last().unwrap());
    g.pass_both();
    g.decide();
    for (top, player) in tops.into_iter().zip([me, them]) {
        assert!(g.s.zone(ZoneKey::Of(player, Zone::Hand)).contains(top));
    }
    (tops[0], tops[1])
}

#[test]
fn an_opponents_hand_is_known_for_as_long_as_the_ability_lasts() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    assert!(g.t.reveals_hands() && g.t.looks_any_time() && !g.t.looks_at_library_top());
    let theirs = g.give(them, LAND.name, Zone::Hand);
    let mine = g.give(me, LAND.name, Zone::Hand);
    g.s.forget(me, theirs);
    g.s.forget(them, mine);
    g.decide();
    assert!(!g.s.knows(me, theirs));

    let reader = g.give(me, MIND_READER.name, Zone::Battlefield);
    g.decide();
    for slot in hand(&g, them) {
        assert!(g.s.knows(me, slot) && g.s.knows(them, slot));
    }
    assert!(!g.s.knows(them, mine), "your own hand stays hidden");
    let (my_draw, their_draw) = all_draw(&mut g);
    assert!(g.s.knows(me, their_draw) && !g.s.knows(them, my_draw));

    g.s.move_object(&mut Sink::off(), reader, Zone::Graveyard, Place::Top)
        .unwrap();
    let (_, later) = all_draw(&mut g);
    assert!(!g.s.knows(me, later), "drawn once the ability has gone");
    assert!(g.s.knows(me, theirs), "seen before");
}
