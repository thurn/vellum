// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultramarines Honour Guard {3}{W}
//! Creature — Astartes Warrior, 2/2
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Other creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 36329db88e9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltramarinesHonourGuard
    .abilities(&[
        Ability::SQUAD,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
