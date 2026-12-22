// Generated from the card store by `just card header`: notes go below the end marker.
//! Integrity {R/W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//!
//! Intervention {2}{R}{W}
//! Instant
//!
//! Intervention deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Phase draft dae800386628: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::IntegrityIntervention,
    PrintedShape::Integrity,
    &[
        Printed::Integrity.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Intervention.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ]))]),
    ],
);
