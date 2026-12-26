//! What a card that enters as a copy needs where another card of the game reads the mana
//! spent to cast it.
//!
//! Implements: none. Selects the capabilities from the game's card definitions.

use vellum_card::{Ability, CardDef, Replaced};

use super::{Capabilities, Capability};
use crate::table::face_facts::FaceFacts;

/// The capabilities that a game with `defs`, whose faces give `found`, has for the permanents
/// that enter as copies.
pub(super) fn copy_capabilities(defs: &[&CardDef], found: Capabilities) -> Capabilities {
    let mut none_reads_or_copies = true;
    let mut copies_others = false;
    if found.contains(Capability::ManaSpent) {
        for face in defs.iter().flat_map(|def| def.faces) {
            let own = face.abilities.iter().map(|a| (a, false));
            let granted = face.grants.iter().map(|a| (a, true));
            for (ability, granted) in own
                .chain(granted)
                .filter(|(a, _)| Ability::copies_as_it_enters(a))
            {
                none_reads_or_copies = false;
                // Another permanent's ability may make any spell enter as a copy.
                copies_others |= granted
                    || (ability.replacement()).is_some_and(|r| r.replaces != Replaced::ThisEnters);
            }
        }
    }
    if none_reads_or_copies {
        return Capabilities::NONE;
    }
    let mut capabilities = Capabilities::of(Capability::CopiesReadManaSpent);
    if (defs.iter().flat_map(|def| def.faces)).any(|face| FaceFacts::of(face).reads_color_spent()) {
        capabilities |= Capability::CopiesReadColorSpent.bit();
    }
    if copies_others {
        capabilities |=
            Capability::ManaSpentOnAnySpell.bit() | Capability::EntersReadingManaSpent.bit();
    }
    capabilities
}
