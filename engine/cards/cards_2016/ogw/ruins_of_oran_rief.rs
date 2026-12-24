// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruins of Oran-Rief
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}. ({C} represents colorless mana.)
//! {T}: Put a +1/+1 counter on target colorless creature that entered this turn.
// End of the generated card header.
// Provisional (unread ae91ac9e3867, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinsOfOranRief
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colorless,
                    Filter::EnteredThisTurn,
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
