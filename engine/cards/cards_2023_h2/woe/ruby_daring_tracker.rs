// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruby, Daring Tracker {R}{G}
//! Legendary Creature — Human Scout, 1/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever Ruby attacks while you control a creature with power 4 or greater, Ruby gets +2/+2
//! until end of turn.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft f2630e31bec8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubyDaringTracker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
