// Generated from the card store by `just card header`: notes go below the end marker.
//! Volition Reins {3}{U}{U}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! When this Aura enters, if enchanted permanent is tapped, untap it.
//! You control enchanted permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolitionReins
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Is(Objects::AttachedTo, Filter::Tapped))
            .effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
