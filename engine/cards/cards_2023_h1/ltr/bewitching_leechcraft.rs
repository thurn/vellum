// Generated from the card store by `just card header`: notes go below the end marker.
//! Bewitching Leechcraft {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature has "If this creature would untap during your untap step, remove a +1/+1
//! counter from it instead. If you do, untap it." (Otherwise, it doesn't untap.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BewitchingLeechcraft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::replacing(
        &const { Replacement::untaps_by_removing(CounterKind::PlusOne) },
    )])
    .card();
