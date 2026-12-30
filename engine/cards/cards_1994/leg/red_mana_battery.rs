// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Mana Battery {4}
//! Artifact
//!
//! {2}, {T}: Put a charge counter on this artifact.
//! {T}, Remove any number of charge counters from this artifact: Add {R}, then add an additional
//! {R} for each charge counter removed this way.
// End of the generated card header.
// Provisional (unread 9ac05e33737b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedManaBattery
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Charge),
            ]),
            &[
                Term::one(ManaColor::Red),
                Term::counted(ManaColor::Red, Amount::Paid(PaidAmount::CountersPaid)),
            ],
        ),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
