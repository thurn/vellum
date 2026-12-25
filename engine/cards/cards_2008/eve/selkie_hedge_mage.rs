// Generated from the card store by `just card header`: notes go below the end marker.
//! Selkie Hedge-Mage {2}{G/U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, if you control two or more Forests, you may gain 3 life.
//! When this creature enters, if you control two or more Islands, you may return target tapped
//! creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 8804ae9f33fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelkieHedgeMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&may(you(), &gain_life(you(), 3))),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
