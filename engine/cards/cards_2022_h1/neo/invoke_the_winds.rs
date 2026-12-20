// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Winds {1}{U}{U}{U}{U}
//! Sorcery
//!
//! Gain control of target artifact or creature. Untap it.
// End of the generated card header.
// Phase draft 3646fac1a107: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvokeTheWinds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            Effect::Untap(target()),
        ]))])
    .card();
