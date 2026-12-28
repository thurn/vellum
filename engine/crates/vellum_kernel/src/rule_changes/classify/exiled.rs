//! Which kind of rule change each permission for its controller to play cards from exile, or to look
//! at them there, is.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::Governed;

use super::super::{RuleKind, Unchecked, of_a_permanent, of_a_spells_characteristics};

/// The kind of `what`, or why no code reads its filter.
pub(super) fn kind(what: Governed) -> Result<RuleKind, Unchecked> {
    let (kind, read) = if let Governed::LookAtExiledWithThis = what {
        (RuleKind::LookAtExiledWithThis, true)
    } else if let Governed::CastOwnedExiledWithThis { spells, .. } = what {
        // Of the face being cast, so of what a spell is alone.
        (
            RuleKind::CastExiledWithThis,
            of_a_spells_characteristics(spells),
        )
    } else if let Governed::PlayFromExile { cards, .. }
    | Governed::CastFromExile { cards, .. }
    | Governed::PlayFromExileOnceEachTurn { cards, .. } = what
    {
        (RuleKind::PlayFromExile, of_a_permanent(cards))
    } else {
        (RuleKind::CastExiledWithThis, true)
    };
    read.then_some(kind).ok_or(Unchecked::Filter)
}
