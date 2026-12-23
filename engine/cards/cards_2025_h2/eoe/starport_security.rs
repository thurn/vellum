// Generated from the card store by `just card header`: notes go below the end marker.
//! Starport Security {W}
//! Artifact Creature — Robot Soldier, 1/1
//!
//! {3}{W}, {T}: Tap another target creature. This ability costs {2} less to activate if you control
//! a creature with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTERED: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            creature(),
            Filter::WithCounter(Some(CounterKind::PlusOne)),
            Filter::Whose(&Players::You),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static DISCOUNT: Amount = Amount::If {
    condition: &COUNTERED,
    then: &Amount::Fixed(2),
    otherwise: &Amount::Fixed(0),
};

pub static CARD: CardDef = Printed::StarportSecurity
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .costs_less_by(&DISCOUNT)
            .target(&TargetSpec::creature().other())
            .effect(&Effect::Tap(target())),
    ])
    .card();
