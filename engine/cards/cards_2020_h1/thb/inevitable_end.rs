// Generated from the card store by `just card header`: notes go below the end marker.
//! Inevitable End {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your upkeep, sacrifice a creature."
// End of the generated card header.
// Provisional (unread 6de54546548b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InevitableEnd
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
    ])
    .card();
