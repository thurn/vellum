//! What the terms of a casting permission or of an offer to cast start on the spell cast.
//!
//! Implements: none. Reads the terms that CR 601.3 lets an effect state.

use vellum_card::CastTerms;
use vellum_kernel::effects::MoveReplacement;

/// The replacement of where a spell cast on `terms` goes as it would be put into a graveyard
/// (see CR 614.1a), wherever it leaves the stack from: exile, or the bottom of its owner's
/// library. The card check refuses both together for an offer.
pub(super) fn replacement(terms: &CastTerms) -> Option<MoveReplacement> {
    if terms.exiled_instead {
        Some(MoveReplacement::ExileInsteadOfGraveyard)
    } else {
        terms
            .bottomed_instead
            .then_some(MoveReplacement::BottomInsteadOfGraveyard)
    }
}
