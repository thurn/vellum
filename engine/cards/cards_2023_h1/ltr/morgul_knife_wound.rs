// Generated from the card store by `just card header`: notes go below the end marker.
//! Morgul-Knife Wound {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-0 and has "At the beginning of your upkeep, exile this creature
//! unless you pay 2 life."
// End of the generated card header.
// Provisional (unread 2bae886327df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorgulKnifeWound
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, 0), Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &exile(this()),
            you(),
            Cost::of_parts(&[CostPart::Life(2)]),
        )),
    ])
    .card();
