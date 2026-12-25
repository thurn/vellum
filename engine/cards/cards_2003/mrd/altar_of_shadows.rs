// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of Shadows {7}
//! Artifact
//!
//! At the beginning of your first main phase, add {B} for each charge counter on this artifact.
//! {7}, {T}: Destroy target creature. Then put a charge counter on this artifact.
// End of the generated card header.
// Provisional (unread c04c13d9960b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AltarOfShadows
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &add_mana_of_kind(
                you(),
                ManaColor::Black,
                Amount::Counters(Objects::This, CounterKind::Charge),
            ),
        ),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                add_counters(this(), CounterKind::Charge, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();
