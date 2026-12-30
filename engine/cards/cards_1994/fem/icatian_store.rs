// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Store
//! Land
//!
//! This land enters tapped.
//! You may choose not to untap this land during your untap step.
//! At the beginning of your upkeep, if this land is tapped, put a storage counter on it.
//! {T}, Remove any number of storage counters from this land: Add {W} for each storage counter
//! removed this way.
// End of the generated card header.
// Provisional (unread 183f675063c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianStore
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&add_counters(this(), CounterKind::Storage, 1)),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Storage),
            ]),
            &[Term::counted(
                ManaColor::White,
                Amount::Paid(PaidAmount::CountersPaid),
            )],
        ),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
