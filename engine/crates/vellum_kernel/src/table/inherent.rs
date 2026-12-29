//! The definitions a [`super::GameTable`] adds by itself, which no card lists among what it
//! creates: they hold rules a player or a card comes to have, whichever card gave them.
//!
//! Implements: none. Adds the definitions whose abilities the rules match.

use vellum_card::definition::Shape;
use vellum_card::designations::{
    CIPHER, CITYS_BLESSING, ENDURING_STORY, EXILED_COMBAT_CAST, RADIATION, SPEED, SUSPEND,
};
use vellum_card::{CardDef, PlayerDesignation};

use super::capability::{Capabilities, Capability};
use crate::ids::CardId;

/// Adds to `defs` the definitions its `capabilities` call for: the city's blessing (see
/// CR 702.131c), an enduring story (see CR 702.195b), the inherent triggered ability of a player with speed (see CR 702.179d), that of rad counters (see CR 729.1), the
/// abilities of a card in exile that an effect gives suspend (see CR 702.62a), and the ability of a
/// creature that a card is encoded on (see CR 702.99a), with the capabilities those abilities need.
pub(super) fn add(defs: &mut Vec<&'static CardDef>, capabilities: &mut Capabilities) {
    for (capability, designation, inherent) in [
        (
            Capability::Ascend,
            PlayerDesignation::CitysBlessing,
            &CITYS_BLESSING,
        ),
        (
            Capability::Storied,
            PlayerDesignation::EnduringStory,
            &ENDURING_STORY,
        ),
    ] {
        if capabilities.contains(capability)
            && !defs
                .iter()
                .any(|def| def.shape == Shape::Designation(designation))
        {
            defs.push(inherent);
        }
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
    if capabilities.contains(Capability::HasCipher) && !holds(defs, &CIPHER) {
        defs.push(&CIPHER);
        *capabilities |= Capability::of(CIPHER.front());
    }
    if capabilities.contains(Capability::ExilesLinkedGrant) && !holds(defs, &EXILED_COMBAT_CAST) {
        defs.push(&EXILED_COMBAT_CAST);
        *capabilities |= Capability::of(EXILED_COMBAT_CAST.front());
    }
    if capabilities.contains(Capability::Radiation) && !holds(defs, &RADIATION) {
        defs.push(&RADIATION);
        *capabilities |= Capability::of(RADIATION.front());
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

    /// The game index of the definition that holds the triggered ability of a creature that a card
    /// is encoded on ([`vellum_card::designations::CIPHER`]), if the game has it: every game with a
    /// card that has cipher.
    #[cold]
    pub fn cipher_card<C: CardId>(&self) -> Option<C> {
        self.index_of(&CIPHER)
    }

    /// The game index of the definition that holds the combat-damage copy-and-cast trigger
    /// granted to a creature for an exiled card linked to it
    /// ([`vellum_card::designations::EXILED_COMBAT_CAST`]).
    #[cold]
    pub fn exiled_combat_cast_card<C: CardId>(&self) -> Option<C> {
        self.index_of(&EXILED_COMBAT_CAST)
    }

    /// The game index of the definition that holds the triggered ability of rad counters
    /// ([`vellum_card::designations::RADIATION`]), if the game has it: every game with a card that
    /// gives a player rad counters. Asked only in such a game, as a step begins, as life is lost
    /// to an effect and as an ability is shown.
    #[cold]
    pub fn radiation_card<C: CardId>(&self) -> Option<C> {
        self.index_of(&RADIATION)
    }
}
