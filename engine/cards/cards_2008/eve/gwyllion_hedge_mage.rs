// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwyllion Hedge-Mage {2}{W/B}
//! Creature — Hag Wizard, 2/2
//!
//! When this creature enters, if you control two or more Plains, you may create a 1/1 white Kithkin
//! Soldier creature token.
//! When this creature enters, if you control two or more Swamps, you may put a -1/-1 counter on
//! target creature.
// End of the generated card header.
// Provisional (unread d644e9090b8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gwyllion Hedge-Mage
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::GwyllionHedgeMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&may(you(), &create_tokens(you(), &KITHKIN_SOLDIER, 1))),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &add_counters(target(), CounterKind::MinusOne, 1),
            )),
    ])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
