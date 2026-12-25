// Generated from the card store by `just card header`: notes go below the end marker.
//! Start Your Engines {3}{R}
//! Sorcery
//!
//! Vehicles you control become artifact creatures until end of turn. Creatures you control get
//! +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread d5c30f17b8f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartYourEngines
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vehicle),
            ])),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
