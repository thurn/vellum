// Generated from the card store by `just card header`: notes go below the end marker.
//! Outlaws' Fury {2}{R}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn. If you control an outlaw, exile the top card
//! of your library. Until the end of your next turn, you may play that card. (Assassins,
//! Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control an outlaw".
const YOU_CONTROL_AN_OUTLAW: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[Filter::OUTLAW, yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::OutlawsFury
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
        if_then(
            YOU_CONTROL_AN_OUTLAW,
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
