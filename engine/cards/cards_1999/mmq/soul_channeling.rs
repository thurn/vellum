// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Channeling {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Pay 2 life: Regenerate enchanted creature.
// End of the generated card header.
// Phase draft 1e9309c779c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulChanneling
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
            .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
