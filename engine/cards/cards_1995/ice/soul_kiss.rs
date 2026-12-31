// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Kiss {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! {B}, Pay 1 life: Enchanted creature gets +2/+2 until end of turn. Activate no more than three
//! times each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulKiss
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(1)]))
            .effect(&modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))
            .activate_three_times_each_turn(),
    ])
    .card();
