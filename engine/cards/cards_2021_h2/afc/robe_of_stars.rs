// Generated from the card store by `just card header`: notes go below the end marker.
//! Robe of Stars {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3.
//! Astral Projection — {1}{W}: Equipped creature phases out. (Treat it and anything attached to it
//! as though they don't exist until its controller's next turn.)
//! Equip {1}
// End of the generated card header.
// Provisional (unread aa02c4e83f2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RobeOfStars
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&phase_out(Objects::AttachedTo)),
        Ability::equip(mana("{1}")),
    ])
    .flavor_words(&[FlavorWord::new(1, "Astral Projection")])
    .card();
