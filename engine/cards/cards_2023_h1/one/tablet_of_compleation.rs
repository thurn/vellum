// Generated from the card store by `just card header`: notes go below the end marker.
//! Tablet of Compleation {2}
//! Artifact
//!
//! {T}: Put an oil counter on this artifact.
//! {T}: Add {C}. Activate only if this artifact has two or more oil counters on it.
//! {1}, {T}: Draw a card. Activate only if this artifact has five or more oil counters on it.
// End of the generated card header.
// Provisional (unread 3b9fff8a309c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TabletOfCompleation
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Oil),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Oil),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
