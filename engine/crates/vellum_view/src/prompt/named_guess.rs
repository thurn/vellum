//! The guess whether a card with the named name is in a player's hand
//! ([`Purpose::GuessCardInHand`](vellum_engine::card::Purpose::GuessCardInHand)).

use vellum_engine::card::ChosenKind;
use vellum_engine::chosen::ChosenValue;
use vellum_engine::{Decision, GameTable, Layout};
use vellum_messages::Msg;

use super::PromptView;

/// "Is Counterspell in their hand?", naming the card the number in the prompt stands for
/// ([`ChosenValue::number`]), or "another card".
pub(super) fn word<L: Layout>(view: &mut PromptView, t: &GameTable, d: &Decision<L>) {
    let name = ChosenValue::<L>::of_number(ChosenKind::CardName, d.prompt.most)
        .map_or_else(|| "Another card".to_owned(), |value| value.name(t));
    view.title = Msg::prompt_guess_card_in_hand_title(name);
}
