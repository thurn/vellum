// Generated from the card store by `just card header`: notes go below the end marker.
//! Pledge of Loyalty {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has protection from each color among permanents you control. This effect
//! doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread 1d9db40f937f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PledgeOfLoyalty
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::ColorsOf(&permanents(Filter::Whose(&Players::You))),
                SparedAuras::This,
            ))],
        }),
    ])
    .card();
