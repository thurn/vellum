//! The rules text of copiable values, taken apart from their other characteristics.
//!
//! Implements: none. Chooses what of an object's values an exchange of text boxes moves.

use vellum_card::{CopyChange, FaceIx};

use super::Copiable;
use super::additions::Addition;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// These values as only their rules text: every ability of the face that is up is among the
    /// [`Copiable::merged_faces`], with those of the cards merged under it, and of the exceptions
    /// only those that give or take an ability stay. The words the text is read through are left
    /// out ([`Copiable::with_words_kept`]). Taking the text of such values again changes nothing.
    ///
    /// # Errors
    ///
    /// [`Full`] past what the layout holds.
    pub(crate) fn rules_text_alone(self, t: &GameTable) -> Result<Copiable<L>, Full> {
        let (card, face) = self.record(t);
        let mut text = Copiable::of_face(card, face);
        let up: &[FaceIx] = match face {
            // A Room has the text of each unlocked half (see CR 709.5).
            FaceIx::FUSED => &[FaceIx::FRONT, FaceIx::BACK],
            FaceIx::LOCKED => &[],
            FaceIx::BACK => &[FaceIx::BACK],
            _ => &[FaceIx::FRONT],
        };
        for &face in up {
            let whole = Addition::every_ability(card, face);
            if !self.additions().any(|addition| addition == whole) {
                text = text.with_addition(whole)?;
            }
        }
        for addition in self.additions() {
            if is_text(addition, t) {
                text = text.with_addition(addition)?;
            }
        }
        Ok(text)
    }

    /// These values with their abilities read through the captured set of words numbered `words`.
    pub(crate) fn with_words_kept(self, words: u8) -> Result<Copiable<L>, Full> {
        self.with_addition(Addition::read_words(words))
    }
}

/// Whether `addition` decides which abilities the values have: those of a merged card, one that an
/// exception gives, or a power, toughness or color in place of the ability that defines it (see
/// CR 707.9d).
fn is_text<C: crate::ids::CardId>(addition: Addition<C>, t: &GameTable) -> bool {
    addition.is_every_ability()
        || addition.defined_value().is_some()
        || addition.changes(t).iter().any(|change| {
            matches!(
                change,
                CopyChange::Has(_)
                    | CopyChange::WithoutSoulbond
                    | CopyChange::AddKeywords(_)
                    | CopyChange::PowerToughness(..)
                    | CopyChange::SourcePowerToughness
                    | CopyChange::Colors(_)
                    | CopyChange::AddColors(_)
                    | CopyChange::KeepColors
            )
        })
}
