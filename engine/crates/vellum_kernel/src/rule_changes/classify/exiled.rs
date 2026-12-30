//! Which kind of rule change each permission for its controller to play cards from exile, or to look
//! at them there, is.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, LinkedCast};

use super::super::filters::paid_beside;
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
    } else if let Governed::CastOneExiledWithThis(spells) = what {
        // Of the face being cast, so of what a spell is alone.
        (
            RuleKind::CastExiledWithThis,
            of_a_spells_characteristics(spells),
        )
    } else if let Governed::LinkedCast(linked) = what {
        if !is_read(linked) {
            return Err(Unchecked::Rule);
        }
        (
            RuleKind::CastExiledWithThis,
            of_a_spells_characteristics(linked.filter)
                && (linked.extra.is_empty() || paid_beside(linked.filter, linked.extra)),
        )
    } else if let Governed::PlayFromExile { cards, .. }
    | Governed::CastFromExile { cards, .. }
    | Governed::PlayFromExileOnceEachTurn { cards, .. } = what
    {
        (RuleKind::PlayFromExile, of_a_permanent(cards))
    } else if let Governed::PlayFromYourExile { cards, spells } = what {
        (
            RuleKind::PlayFromExile,
            of_a_permanent(cards) && of_a_spells_characteristics(spells),
        )
    } else {
        (RuleKind::CastExiledWithThis, true)
    };
    read.then_some(kind).ok_or(Unchecked::Filter)
}

/// Whether the rules read the limits of `linked` together. A permission for one spell each turn is
/// counted as a spell is cast for nothing, and one with another cost is a way of casting that
/// waives none. A limit on mana values is read with an X of 0, which only a spell cast for nothing
/// is sure to have (see CR 107.3b), and is an amount the permanent's controller can read at any time.
fn is_read(linked: &LinkedCast) -> bool {
    let beside = !linked.extra.is_empty();
    (linked.free || !linked.once && linked.max.is_none())
        && !(beside && linked.free)
        && linked.max.is_none_or(|max| !max.needs_a_resolution())
}
