// Generated from the card store by `just card header`: notes go below the end marker.
//! Engineered Might {3}{G}{W}
//! Sorcery
//!
//! Choose one —
//! • Target creature gets +5/+5 and gains trample until end of turn.
//! • Creatures you control get +2/+2 and gain vigilance until end of turn.
// End of the generated card header.
// Phase draft a3d6153c35a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngineeredMight
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(5, 5),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
