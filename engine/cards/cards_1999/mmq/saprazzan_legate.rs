// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Legate {3}{U}
//! Creature — Merfolk Soldier, 1/3
//!
//! If an opponent controls a Mountain and you control an Island, you may cast this spell without
//! paying its mana cost.
//! Flying
// End of the generated card header.
// Provisional (unread 3aff45a0f809, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanLegate
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::alternative_if(
        &Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        ManaCost::NONE,
        &[],
    )])
    .card();
