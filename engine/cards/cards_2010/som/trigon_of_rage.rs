// Generated from the card store by `just card header`: notes go below the end marker.
//! Trigon of Rage {2}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {R}{R}, {T}: Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Target creature gets +3/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 26b69a383e1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrigonOfRage
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{R}{R}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
