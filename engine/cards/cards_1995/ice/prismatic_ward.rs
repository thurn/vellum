// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Ward {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a color.
//! Prevent all damage that would be dealt to enchanted creature by sources of the chosen color.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::replacing(&Replacement::prevents_damage_matching(&DamageMatch {
            source: Filter::Chosen(ChosenKind::Color),
            to: Some(Recipients::Permanents(Objects::AttachedTo)),
            combat: None,
        })),
    ])
    .card();
