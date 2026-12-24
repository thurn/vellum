// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Repurposing {4}{B}{B}
//! Instant
//!
//! Exile target creature. Incubate 3. (Create an Incubator token with three +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread b28aea0da1cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessRepurposing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))),
        ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
