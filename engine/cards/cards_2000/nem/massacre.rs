// Generated from the card store by `just card header`: notes go below the end marker.
//! Massacre {2}{B}{B}
//! Sorcery
//!
//! If an opponent controls a Plains and you control a Swamp, you may cast this spell without paying
//! its mana cost.
//! All creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 54a53d3f316e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Massacre
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::alternative_if(
        &Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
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
