// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Courage {2}{R}{R}
//! Enchantment Creature — Dog Glimmer, 3/3
//!
//! Whenever another creature you control enters, it gets +2/+0 and gains haste until end of turn.
//! When Enduring Courage dies, if it was a creature, return it to the battlefield under its owner's
//! control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::EnduringCourage
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(creature_you_control()),
        ))
        .effect(&modify(
            that_card(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        returns_as_an_enchantment(),
    ])
    .card();
