// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond City
//! Land
//!
//! This land enters with a shield counter on it. (If it would be dealt damage or destroyed, remove
//! a shield counter from it instead.)
//! {T}: Add {C}.
//! {T}: Move a shield counter from this land onto target creature. Activate only if two or more
//! creatures entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (unread 2342e3ef91c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondCity
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::Shield, this(), target())),
    ])
    .card();
