// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Inquisitor {W}{W}
//! Creature — Human Soldier, 2/2
//!
//! First strike, vigilance
//! Protection from Vampires, from Werewolves, and from Zombies
// End of the generated card header.
// Provisional (unread 5bdb570d148a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteInquisitor
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[
            Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Vampire))),
            Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Werewolf))),
            Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Zombie))),
        ],
    })])
    .card();
