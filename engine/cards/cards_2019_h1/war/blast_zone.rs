// Generated from the card store by `just card header`: notes go below the end marker.
//! Blast Zone
//! Land
//!
//! This land enters with a charge counter on it.
//! {T}: Add {C}.
//! {X}{X}, {T}: Put X charge counters on this land.
//! {3}, {T}, Sacrifice this land: Destroy each nonland permanent with mana value equal to the
//! number of charge counters on this land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlastZone
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(1),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP])).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Charge,
                count: Amount::X,
            },
        ),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &destroy(permanents(Filter::All(&[
                nonland(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Charge)),
                ),
            ]))),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
