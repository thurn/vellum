// Generated from the card store by `just card header`: notes go below the end marker.
//! Requisition Raid {W}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Destroy target artifact.
//! + {1} — Destroy target enchantment.
//! + {1} — Put a +1/+1 counter on each creature target player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RequisitionRaid
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &add_counters(
                permanents_controlled_by(&target_player(), creature()),
                CounterKind::PlusOne,
                1,
            ),
            &[TargetSpec::player()],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();
