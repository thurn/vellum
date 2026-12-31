//! The guess whether a card with the named name is in a player's hand
//! ([`Purpose::GuessCardInHand`](vellum_engine::card::Purpose::GuessCardInHand)).

use vellum_engine::card::ChosenKind;
use vellum_engine::chosen::ChosenValue;
use vellum_engine::{Decision, GameTable, Layout};
use vellum_messages::Msg;

use super::PromptView;

/// "Is Counterspell in their hand?", naming the card the number in the prompt stands for. A number
/// past the game's cards is "another card".
pub(super) fn word<L: Layout>(view: &mut PromptView, t: &GameTable, d: &Decision<L>) {
    let number = u32::from(d.prompt.most);
    let name = ChosenValue::<L>::of_x(ChosenKind::CardName, number)
        .map_or_else(|| "Another card".to_owned(), |value| value.name(t));
    view.title = Msg::prompt_guess_card_in_hand_title(name);
}
