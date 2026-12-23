// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunseed Nurturer {2}{W}
//! Creature — Human Druid Wizard, 1/1
//!
//! At the beginning of your end step, if you control a creature with power 5 or greater, you may
//! gain 2 life.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 1b2bd0b0b68a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunseedNurturer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(5),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &gain_life(you(), 2))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
