// Generated from the card store by `just card header`: notes go below the end marker.
//! Una Chin-Riley, Number One {4}{W}
//! Legendary Creature — Illyrian Officer, 4/5
//!
//! Whenever you attack while creatures you control have total power 8 or greater, target attacking
//! creature gets +2/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 6129deea24fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnaChinRileyNumberOne
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .triggers_while(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
