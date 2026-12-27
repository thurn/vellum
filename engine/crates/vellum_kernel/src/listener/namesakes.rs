//! The triggers other than a cast's whose matcher compares names with the cards exiled with the
//! ability's source (see CR 607.2a): "whenever you play a card with the same name as one of the
//! exiled cards", "whenever a land an opponent controls with the same name as the exiled card
//! enters".
//!
//! Implements: none. Says which such triggers the trigger matcher reads.

use vellum_card::{Filter, Objects, Subject, Trigger, TriggerEvent};

use crate::event::EventKind;

/// Whether the matcher of `kind`, which is not a cast, finds the cards exiled with the source of
/// `trigger` to compare their names with that of an object `filter` accepts. An entry is matched
/// one permanent at a time, for an ability of a permanent: a delayed ability has no source here.
pub(super) fn finds_exiled(trigger: &Trigger, kind: EventKind, filter: &Filter) -> bool {
    (kind == EventKind::Played && matches!(filter, Filter::SameNameAs(Objects::ExiledWithThis)))
        || (kind == EventKind::Enters
            && trigger.event == TriggerEvent::Enters
            && matches!(trigger.subject, Subject::A(_))
            && !trigger.batched
            && !trigger.delayed
            && filter.is_named_as_exiled())
}
