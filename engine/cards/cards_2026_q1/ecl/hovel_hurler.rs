// Generated from the card store by `just card header`: notes go below the end marker.
//! Hovel Hurler {3}{R/W}{R/W}
//! Creature — Giant Warrior, 6/7
//!
//! This creature enters with two -1/-1 counters on it.
//! {R/W}{R/W}, Remove a counter from this creature: Another target creature you control gets +1/+0
//! and gains flying until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5e72abd80f4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HovelHurler
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{R/W}{R/W}"), &[CostPart::remove_any()]))
            .as_a_sorcery()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
