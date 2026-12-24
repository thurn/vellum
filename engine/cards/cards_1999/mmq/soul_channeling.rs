// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Channeling {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Pay 2 life: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread 1e9309c779c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulChanneling
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
            .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
