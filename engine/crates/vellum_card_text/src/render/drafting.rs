//! The text of the lines that work only during a draft, and of what a filter reads of one.

use super::Ctx;
use crate::ability::{Ability, Drafting};

/// How "one or more of [some colors]" begins.
pub(super) const ONE_OR_MORE_OF: &str = "one or more of";

impl Ctx {
    /// The paragraph of an ability that works only during a draft, or none for any other.
    pub(super) fn drafting(ability: &Ability) -> Option<String> {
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
