// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Mana Battery {4}
//! Artifact
//!
//! {2}, {T}: Put a charge counter on this artifact.
//! {T}, Remove any number of charge counters from this artifact: Add {G}, then add an additional
//! {G} for each charge counter removed this way.
// End of the generated card header.
// Provisional (unread d55d8ad80dc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenManaBattery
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
                Term::one(ManaColor::Green),
                Term::counted(ManaColor::Green, Amount::Paid(PaidAmount::CountersPaid)),
            ],
        ),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
