//! Which replaced moves link the exiled card to the permanent with the ability.
//!
//! Implements: none. Classifies the replacements that the rules apply to a move.

use vellum_card::{CardDef, Zone};

use crate::event::{ReplacementKind, Replaces};

/// `mask` for an ability of `def` that puts an object into `instead` rather than where it would go.
/// Exiled, the card is linked to this permanent where another ability of it refers to the cards
/// exiled with it (see CR 607.2b), so this exile differs from another permanent's.
pub(super) fn exiled(mask: Replaces, def: &CardDef, instead: Zone) -> Replaces {
    if instead == Zone::Exile && def.reads_exiled_with() {
        mask | ReplacementKind::ExileLink | ReplacementKind::MoveChoice
    } else {
        mask
    }
}
