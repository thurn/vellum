//! What the emblems that a card gives need of a game.
//!
//! Implements: none. Finds the mechanics a game's card pool can use.

use vellum_card::{AbilityKind, CardDef};

#[cfg(doc)]
use crate::table::Capability;

/// Whether `def` gives a player an emblem with a static ability ([`Capability::EmblemStatics`]).
pub(super) fn gives_static_emblem(def: &CardDef) -> bool {
    let mut found = false;
    def.emblems(&mut |emblem| found |= crate::static_ability::emblem_has_static(emblem));
    found
}

/// Whether `def` gives a player an emblem about the cards exiled with the permanent that gave it
/// ([`Capability::LinksEmblems`]).
pub(super) fn gives_linked_emblem(def: &CardDef) -> bool {
    let mut found = false;
    def.emblems(&mut |emblem| found |= crate::static_ability::speaks_of_giver(emblem));
    found
}

/// Whether `def` gives a player an emblem with an ability that triggers as a permanent leaves the
/// battlefield ([`Capability::EmblemsLookBack`]).
pub(super) fn gives_emblem_looking_back(def: &CardDef) -> bool {
    let mut found = false;
    def.emblems(&mut |emblem| {
        found |= crate::listener::of(emblem).is_ok_and(|(listeners, _)| {
            (listeners.iter()).any(|l| crate::event::Listens::LEAVING.hears(l.kind))
        });
    });
    found
}

/// Whether `def` gives a player an emblem with an activated ability, which priority decisions
/// look for where they look for those of cards off the battlefield
/// ([`Capability::ActivatesFromGraveyardOrExile`]).
pub(super) fn gives_activated_emblem(def: &CardDef) -> bool {
    let mut found = false;
    def.emblems(&mut |emblem| {
        found |= (emblem.faces.iter().flat_map(|face| face.abilities))
            .any(|ability| ability.kind() == AbilityKind::Activated);
    });
    found
}
