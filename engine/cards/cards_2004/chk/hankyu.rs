// Generated from the card store by `just card header`: notes go below the end marker.
//! Hankyu {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}: Put an aim counter on Hankyu" and "{T}, Remove all aim counters from
//! Hankyu: This creature deals damage to any target equal to the number of aim counters removed
//! this way."
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Hankyu
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[
        Ability::activated(Cost::TAP).effect(&add_counters(granter(), CounterKind::Aim, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_all_from_granter(CounterKind::Aim),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&damage_from(
            this(),
            &Recipients::target(SpecIx::new(0)),
            Amount::Paid(PaidAmount::CountersPaid),
        )),
    ])
    .card();
