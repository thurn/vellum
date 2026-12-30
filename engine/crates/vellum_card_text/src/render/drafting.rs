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
                Drafting::DraftAtRandom => {
                    "As long as this card is face up during the draft, you can't look at booster \
                     packs and must draft cards at random. After you draft three cards this way, \
                     turn this card face down. (You may look at cards as you draft them.)"
                }
                Drafting::TurnDownToLookAtNext => {
                    "During the draft, you may turn this card face down. If you do, look at the \
                     next card drafted by a player of your choice."
                }
                Drafting::ExtraPickThenSkipPack => {
                    "As you draft a card, you may draft an additional card from that booster \
                     pack. If you do, turn this card face down, then pass the next booster pack \
                     without drafting a card from it. (You may look at that booster pack.)"
                }
                Drafting::RemoveDraftedFaceUp => {
                    "As you draft a card, you may remove it from the draft face up. (It isn't in \
                     your card pool.)"
                }
                Drafting::NoteCreatureName => {
                    "As you draft a creature card, you may reveal it, note its name, then turn \
                     this card face down."
                }
                Drafting::NoteCreatureTypes => {
                    "As you draft a creature card, you may reveal it, note its creature types, \
                     then turn this card face down."
                }
                Drafting::NoteCardName => {
                    "As you draft a card, you may reveal it, note its name, then turn this card \
                     face down."
                }
                Drafting::RevealAndGuessNext => {
                    "Reveal this card as you draft it. The next time a player drafts a card from \
                     this booster pack, guess that card's name. Then that player reveals the \
                     drafted card."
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

    /// The names a draft noted for the cards with this one's name, worded after the line that has
    /// them noted: Aether Searcher's are "noted as you drafted", and the others "you noted".
    pub(super) fn noted_name(&self) -> String {
        let as_drafted = self.face.is_some_and(|face| {
            (face.abilities.iter())
                .any(|a| a.drafting_line() == Some(&Drafting::RevealAndNoteNextName))
        });
        if as_drafted {
            format!("a name noted as you drafted cards named {}", self.name)
        } else {
            format!("a name you noted for cards named {}", self.name)
        }
    }

    /// The creature types a draft noted for the cards with this one's name.
    pub(super) fn noted_type(&self) -> String {
        format!("a type you noted for cards named {}", self.name)
    }

    /// "If you removed a creature card with flying from the draft with cards named [this card],
    /// this creature has flying. The same is true for ..." ([`crate::LentFrom::RemovedFromDraft`]).
    pub(super) fn keywords_removed_from_draft(
        &mut self,
        layer: &crate::LayerSpec,
    ) -> Option<String> {
        if layer.condition.is_some() {
            return None;
        }
        let [
            crate::Modification::BorrowKeywords {
                keywords,
                from: crate::LentFrom::RemovedFromDraft,
            },
        ] = layer.modifications
        else {
            return None;
        };
        let card = self.name.clone();
        self.has_each_of(layer.affected, *keywords, |first, _| {
            format!(
                "you removed a creature card with {first} from the draft with cards named {card}"
            )
        })
    }

    /// The creature cards removed from the draft with the cards of this one's name.
    pub(super) fn removed_from_draft(&self) -> String {
        format!(
            "the creature cards you removed from the draft with cards named {}",
            self.name
        )
    }
}
