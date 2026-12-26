//! Openings in which a player discards a card to which a rule change gives madness
//! ([`vellum_card::Governed::GrantMadness`]).

use vellum_card::{CardDef, Filter};
use vellum_scenario::{Action, P0, P1};

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::{add_lands_for, cost_partner};
use crate::names;

/// Discards a hand of one card without asking which.
const OUTLET: &str = names::ONE_WITH_NOTHING;

/// The rule's player discards a card that `cards` accepts, one that it doesn't, and their opponent
/// discards one that it accepts. Only the first is exiled, and may be cast for its mana cost.
pub(in crate::derive::recipe) fn given(
    def: &'static CardDef,
    place: Place,
    cards: Filter,
) -> impl Iterator<Item = Opening> {
    let other = Filter::Not(Box::leak(Box::new(cards)));
    [
        (P0, cards, "discard a card given madness"),
        (P0, other, "discard a card given no madness"),
        (P1, cards, "the opponent discards a card given no madness"),
    ]
    .into_iter()
    .filter_map(move |(player, filter, label)| {
        let card = cost_partner(def, player, filter, 1)?;
        let mut out = Opening::new(def, place, label);
        out.own_turn(player);
        out.start.setup.players[player.index()].hand = Vec::leak(vec![OUTLET, card]);
        for card in [OUTLET, card] {
            out.admit(def, card);
            add_lands_for(&mut out, player, card, 1);
        }
        out.stimuli.extend([
            Stimulus::Try(Action::cast(player, OUTLET)),
            Stimulus::Try(Action::Resolve),
            Stimulus::Keep,
        ]);
        Some(out)
    })
}
