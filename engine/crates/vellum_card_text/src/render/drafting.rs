//! The text of the lines that work only during a draft, and of what a filter reads of one.

use super::Ctx;
use crate::ability::{Ability, Drafting};

/// How "one or more of [some colors]" begins.
pub(super) const ONE_OR_MORE_OF: &str = "one or more of";

impl Ctx {
    /// The paragraph of an ability that works only during a draft, or none for any other.
    pub(super) fn drafting(&self, ability: &Ability) -> Option<String> {
        Some(
            match *ability.drafting_line()? {
                Drafting::FaceUp => "Draft this card face up.",
                Drafting::InsteadDraftWholePack => {
                    "Instead of drafting a card from a booster pack, you may draft each card \
                     in that booster pack, one at a time. If you do, turn this card face down \
                     and you can't draft cards for the rest of this draft round."
                }
                Drafting::ExtraPick => {
                    "As you draft a card, you may draft an additional card from that booster \
                     pack. If you do, put this card into that booster pack."
                }
                Drafting::RevealAndNoteNextName => {
                    "Reveal this card as you draft it. Reveal the next card you draft and note \
                     its name."
                }
                Drafting::ReceiveLastCards => {
                    return Some(format!(
                        "Each player passes the last card from each booster pack to a player \
                         who drafted a card named {}.",
                        self.name
                    ));
                }
                Drafting::RemoveDrafted => {
                    "As you draft a card, you may remove it from the draft face down. (Those \
                     cards aren't in your card pool.)"
                }
                Drafting::RevealAndLookAtNext => {
                    "Reveal this card as you draft it. You may look at the next card drafted \
                     from this booster pack."
                }
                Drafting::RevealAndNotePasser => {
                    "Reveal this card as you draft it and note the player who passed it to you."
                }
                Drafting::ExchangeAfterDraft => {
                    "Immediately after the draft, you may reveal a card in your card pool. Each \
                     other player may offer you one card in their card pool in exchange. You may \
                     accept any one offer."
                }
                Drafting::AddBoosterPack => {
                    "Reveal this card as you draft it. After you draft this card, you may add a \
                     booster pack to the draft. (Your next pick is from that booster pack. Pass \
                     it to the next player and it's drafted this draft round.)"
                }
                Drafting::RevealAndNotePickNumber => {
                    "Reveal this card as you draft it and note how many cards you've drafted \
                     this draft round, including this card."
                }
                Drafting::TurnDownToLookAtPack => {
                    "During the draft, you may turn this card face down. If you do, look at any \
                     unopened booster pack in the draft or any booster pack not being looked at \
                     by another player."
                }
                Drafting::RevealAndChooseColors => {
                    "Reveal this card as you draft it. The player to your right chooses a \
                     color, you choose another color, then the player to your left chooses a \
                     third color."
                }
            }
            .to_owned(),
        )
    }

    /// The colors a draft noted for the cards with this one's name.
    pub(super) fn noted_colors(&self) -> String {
        format!("the colors chosen as you drafted cards named {}", self.name)
    }
}
