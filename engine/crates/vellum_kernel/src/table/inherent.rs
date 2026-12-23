//! The definitions a [`super::GameTable`] adds by itself, which no card lists among what it
//! creates: they hold rules a player or a card comes to have, whichever card gave them.
//!
//! Implements: none. Adds the definitions whose abilities the rules match.

use vellum_card::definition::Shape;
use vellum_card::designations::{CITYS_BLESSING, SPEED, SUSPEND};
use vellum_card::{CardDef, PlayerDesignation};

use super::capability::{Capabilities, Capability};
use crate::ids::CardId;

/// Adds to `defs` the definitions its `capabilities` call for: the city's blessing (see
/// CR 702.131c), the inherent triggered ability of a player with speed (see CR 702.179d), and
/// the abilities of a card in exile that an effect gives suspend (see CR 702.62a), with the
/// capabilities those abilities need.
pub(super) fn add(defs: &mut Vec<&'static CardDef>, capabilities: &mut Capabilities) {
    if capabilities.contains(Capability::Ascend)
        && !defs
            .iter()
            .any(|def| def.shape == Shape::Designation(PlayerDesignation::CitysBlessing))
    {
        defs.push(&CITYS_BLESSING);
    }
    let holds = |defs: &[&'static CardDef], inherent: &'static CardDef| {
        defs.iter().any(|&def| std::ptr::eq(def, inherent))
    };
    if capabilities.contains(Capability::Speed) && !holds(defs, &SPEED) {
        defs.push(&SPEED);
    }
    if capabilities.contains(Capability::GivesSuspend) && !holds(defs, &SUSPEND) {
        defs.push(&SUSPEND);
        *capabilities |= Capability::of(SUSPEND.front());
    }
}

impl super::GameTable {
    /// The game index of the definition that holds suspend's triggered abilities for the cards
    /// an effect gives it ([`vellum_card::designations::SUSPEND`]), if the game has it: every
    /// game with a card that gives suspend. Asked only for such a card, so the table keeps no
    /// place for it.
    #[cold]
    pub fn suspend_card<C: CardId>(&self) -> Option<C> {
        self.index_of(&SUSPEND)
    }
}
