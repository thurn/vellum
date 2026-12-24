//! What player 0 or the opponent does so that a later step has something to count: cards
//! drawn by cycling, and permanent cards milled.

use vellum_card::{CardDef, Seat, TurnStep};
use vellum_scenario::{Action, P0};

use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::Opening;
use crate::{names, props};

/// Add a cycling ability whose only costs are two mana and the card itself.
/// Each activation both discards the card and draws a fresh one.
pub(in crate::derive) fn cycle_cards(
    def: &CardDef,
    opening: &mut Opening,
    player: Seat,
    count: u8,
) {
    let card = names::KEENEYE_AVEN;
    let setup = &mut opening.start.setup.players[player.index()];
    let mut hand = setup.hand.to_vec();
    hand.extend(std::iter::repeat_n(card, usize::from(count)));
    setup.hand = Vec::leak(hand);
    opening.admit(def, card);
    for _ in 0..count {
        opening.permanent(player, names::ISLAND);
        opening.permanent(player, names::ISLAND);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(player, card, 0)));
    }
}

/// Player 0 mills two permanent cards, and so descends (CR 700.11), before their end step.
pub(in crate::derive) fn descend_before_end_step(def: &'static CardDef, place: Place) -> Opening {
    let mut opening = Opening::new(def, place, "mill permanent cards before end step");
    opening.start = opening.start.library(
        P0,
        &[
            props::VANILLA.card,
            props::FLIER.card,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    );
    opening.cast(def, P0, names::MENTAL_NOTE);
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::End));
    opening
}
